//! Cliente mínimo de msgpack-RPC pro `nvim --embed`: o modo vim roda um
//! neovim de verdade por baixo, então todo bind funciona igual ao do editor.
//!
//! Só o necessário: codificar e decodificar msgpack e fazer chamadas
//! síncronas. Uma thread lê as respostas, e cada chamada tem prazo: se o nvim
//! travar, a chamada falha em vez de congelar o jogo.

use std::{
    io::{self, BufReader, BufWriter, Read, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::Duration,
};

/// Quanto uma chamada espera a resposta antes de desistir.
const TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Bin(Vec<u8>),
    Array(Vec<Value>),
    Map(Vec<(Value, Value)>),
    Ext(i8, Vec<u8>),
}

impl Value {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Value]> {
        match self {
            Value::Array(a) => Some(a),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// Campo `key` de um mapa.
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(m) => m
                .iter()
                .find(|(k, _)| k.as_str() == Some(key))
                .map(|(_, v)| v),
            _ => None,
        }
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Value::Str(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Value::Str(s)
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Value::Int(n)
    }
}

impl From<usize> for Value {
    fn from(n: usize) -> Self {
        Value::Int(n as i64)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Value::Bool(b)
    }
}

impl<T: Into<Value>> From<Vec<T>> for Value {
    fn from(v: Vec<T>) -> Self {
        Value::Array(v.into_iter().map(Into::into).collect())
    }
}

fn len_header(out: &mut Vec<u8>, n: usize, fix: Option<(u8, usize)>, codes: [u8; 3]) {
    match fix {
        Some((base, max)) if n < max => out.push(base | n as u8),
        _ if n < 256 && codes[0] != 0 => out.extend([codes[0], n as u8]),
        _ if n < 65536 => {
            out.push(codes[1]);
            out.extend((n as u16).to_be_bytes());
        }
        _ => {
            out.push(codes[2]);
            out.extend((n as u32).to_be_bytes());
        }
    }
}

pub fn encode(v: &Value, out: &mut Vec<u8>) {
    match v {
        Value::Nil => out.push(0xc0),
        Value::Bool(b) => out.push(if *b { 0xc3 } else { 0xc2 }),
        Value::Int(n) => {
            let n = *n;
            if (0..128).contains(&n) {
                out.push(n as u8);
            } else if (-32..0).contains(&n) {
                out.push(n as i8 as u8);
            } else if n >= 0 {
                out.push(0xcf);
                out.extend((n as u64).to_be_bytes());
            } else {
                out.push(0xd3);
                out.extend(n.to_be_bytes());
            }
        }
        Value::Float(f) => {
            out.push(0xcb);
            out.extend(f.to_be_bytes());
        }
        Value::Str(s) => {
            len_header(out, s.len(), Some((0xa0, 32)), [0xd9, 0xda, 0xdb]);
            out.extend(s.as_bytes());
        }
        Value::Bin(b) => {
            len_header(out, b.len(), None, [0xc4, 0xc5, 0xc6]);
            out.extend(b);
        }
        Value::Array(a) => {
            len_header(out, a.len(), Some((0x90, 16)), [0, 0xdc, 0xdd]);
            for x in a {
                encode(x, out);
            }
        }
        Value::Map(m) => {
            len_header(out, m.len(), Some((0x80, 16)), [0, 0xde, 0xdf]);
            for (k, x) in m {
                encode(k, out);
                encode(x, out);
            }
        }
        Value::Ext(t, data) => {
            len_header(out, data.len(), None, [0xc7, 0xc8, 0xc9]);
            out.push(*t as u8);
            out.extend(data);
        }
    }
}

fn bytes<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
    let mut b = [0; N];
    r.read_exact(&mut b)?;
    Ok(b)
}

fn vec(r: &mut impl Read, n: usize) -> io::Result<Vec<u8>> {
    let mut b = vec![0; n];
    r.read_exact(&mut b)?;
    Ok(b)
}

fn array(r: &mut impl Read, n: usize) -> io::Result<Value> {
    (0..n)
        .map(|_| decode(r))
        .collect::<io::Result<_>>()
        .map(Value::Array)
}

fn map(r: &mut impl Read, n: usize) -> io::Result<Value> {
    (0..n)
        .map(|_| Ok((decode(r)?, decode(r)?)))
        .collect::<io::Result<_>>()
        .map(Value::Map)
}

fn string(r: &mut impl Read, n: usize) -> io::Result<Value> {
    Ok(Value::Str(
        String::from_utf8_lossy(&vec(r, n)?).into_owned(),
    ))
}

fn ext(r: &mut impl Read, n: usize) -> io::Result<Value> {
    let [t] = bytes::<1>(r)?;
    Ok(Value::Ext(t as i8, vec(r, n)?))
}

pub fn decode(r: &mut impl Read) -> io::Result<Value> {
    let [b] = bytes::<1>(r)?;
    let u8_ = |r: &mut _| bytes::<1>(r).map(|[x]| x as usize);
    let u16_ = |r: &mut _| bytes::<2>(r).map(|x| u16::from_be_bytes(x) as usize);
    let u32_ = |r: &mut _| bytes::<4>(r).map(|x| u32::from_be_bytes(x) as usize);
    Ok(match b {
        0x00..=0x7f => Value::Int(b as i64),
        0x80..=0x8f => map(r, (b & 0x0f) as usize)?,
        0x90..=0x9f => array(r, (b & 0x0f) as usize)?,
        0xa0..=0xbf => string(r, (b & 0x1f) as usize)?,
        0xc0 => Value::Nil,
        0xc2 => Value::Bool(false),
        0xc3 => Value::Bool(true),
        0xc4 => {
            let n = u8_(r)?;
            Value::Bin(vec(r, n)?)
        }
        0xc5 => {
            let n = u16_(r)?;
            Value::Bin(vec(r, n)?)
        }
        0xc6 => {
            let n = u32_(r)?;
            Value::Bin(vec(r, n)?)
        }
        0xc7 => {
            let n = u8_(r)?;
            ext(r, n)?
        }
        0xc8 => {
            let n = u16_(r)?;
            ext(r, n)?
        }
        0xc9 => {
            let n = u32_(r)?;
            ext(r, n)?
        }
        0xca => Value::Float(f32::from_be_bytes(bytes(r)?) as f64),
        0xcb => Value::Float(f64::from_be_bytes(bytes(r)?)),
        0xcc => Value::Int(u8_(r)? as i64),
        0xcd => Value::Int(u16_(r)? as i64),
        0xce => Value::Int(u32_(r)? as i64),
        0xcf => Value::Int(u64::from_be_bytes(bytes(r)?) as i64),
        0xd0 => Value::Int(i8::from_be_bytes(bytes(r)?) as i64),
        0xd1 => Value::Int(i16::from_be_bytes(bytes(r)?) as i64),
        0xd2 => Value::Int(i32::from_be_bytes(bytes(r)?) as i64),
        0xd3 => Value::Int(i64::from_be_bytes(bytes(r)?)),
        0xd4 => ext(r, 1)?,
        0xd5 => ext(r, 2)?,
        0xd6 => ext(r, 4)?,
        0xd7 => ext(r, 8)?,
        0xd8 => ext(r, 16)?,
        0xd9 => {
            let n = u8_(r)?;
            string(r, n)?
        }
        0xda => {
            let n = u16_(r)?;
            string(r, n)?
        }
        0xdb => {
            let n = u32_(r)?;
            string(r, n)?
        }
        0xdc => {
            let n = u16_(r)?;
            array(r, n)?
        }
        0xdd => {
            let n = u32_(r)?;
            array(r, n)?
        }
        0xde => {
            let n = u16_(r)?;
            map(r, n)?
        }
        0xdf => {
            let n = u32_(r)?;
            map(r, n)?
        }
        0xe0..=0xff => Value::Int(b as i8 as i64),
        0xc1 => return Err(io::Error::other("msgpack: byte 0xc1 não existe")),
    })
}

/// Um `nvim --embed --headless --clean` rodando, com as chamadas síncronas.
pub struct Nvim {
    child: Child,
    stdin: BufWriter<ChildStdin>,
    replies: Receiver<Value>,
    next_id: i64,
}

impl Nvim {
    /// Sobe o nvim sem config nenhuma do usuário (`--clean`): os binds são os
    /// de fábrica, os mesmos das receitas.
    pub fn spawn() -> io::Result<Self> {
        let mut child = Command::new("nvim")
            .args(["--embed", "--headless", "--clean", "-n", "-i", "NONE"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = BufWriter::new(child.stdin.take().expect("stdin"));
        let stdout = child.stdout.take().expect("stdout");
        let (tx, replies) = mpsc::channel();
        thread::spawn(move || {
            let mut r = BufReader::new(stdout);
            while let Ok(v) = decode(&mut r) {
                if tx.send(v).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            stdin,
            replies,
            next_id: 1,
        })
    }

    /// Chama um método da API e espera a resposta.
    pub fn call(&mut self, method: &str, args: Vec<Value>) -> io::Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        let msg = Value::Array(vec![
            Value::Int(0),
            Value::Int(id),
            method.into(),
            Value::Array(args),
        ]);
        let mut buf = Vec::new();
        encode(&msg, &mut buf);
        self.stdin.write_all(&buf)?;
        self.stdin.flush()?;
        loop {
            let v = match self.replies.recv_timeout(TIMEOUT) {
                Ok(v) => v,
                Err(RecvTimeoutError::Timeout) => {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        format!("nvim não respondeu {method}"),
                    ));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(io::Error::new(io::ErrorKind::BrokenPipe, "o nvim fechou"));
                }
            };
            // [1, id, erro, resultado]; notificação ([2, ...]) e resposta
            // atrasada de outra chamada são ignoradas
            let Some(a) = v.as_array() else { continue };
            if a.len() != 4 || a[0].as_i64() != Some(1) || a[1].as_i64() != Some(id) {
                continue;
            }
            if a[2] != Value::Nil {
                let msg = a[2]
                    .as_array()
                    .and_then(|e| e.get(1))
                    .and_then(Value::as_str)
                    .unwrap_or("erro")
                    .to_string();
                return Err(io::Error::other(format!("{method}: {msg}")));
            }
            return Ok(a[3].clone());
        }
    }

    /// Manda teclas, na notação do vim (`<Esc>`, `<C-a>`, `<lt>`).
    pub fn input(&mut self, keys: &str) -> io::Result<()> {
        self.call("nvim_input", vec![keys.into()]).map(|_| ())
    }

    /// Modo atual e se o nvim está esperando o resto de um comando (`3`, `f`,
    /// `"`): aí só as chamadas rápidas respondem, as outras ficam na fila.
    pub fn mode(&mut self) -> io::Result<(String, bool)> {
        let m = self.call("nvim_get_mode", vec![])?;
        let mode = m.get("mode").and_then(Value::as_str).unwrap_or("n");
        let blocking = m.get("blocking").and_then(Value::as_bool).unwrap_or(false);
        Ok((mode.to_string(), blocking))
    }

    pub fn lua(&mut self, code: &str, args: Vec<Value>) -> io::Result<Value> {
        self.call("nvim_exec_lua", vec![code.into(), Value::Array(args)])
    }
}

impl Drop for Nvim {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(v: Value) {
        let mut buf = Vec::new();
        encode(&v, &mut buf);
        assert_eq!(decode(&mut buf.as_slice()).unwrap(), v);
    }

    #[test]
    fn msgpack_roundtrips() {
        for n in [
            0,
            1,
            127,
            128,
            255,
            70000,
            -1,
            -32,
            -33,
            -70000,
            i64::MAX,
            i64::MIN,
        ] {
            roundtrip(Value::Int(n));
        }
        roundtrip(Value::Nil);
        roundtrip(Value::Bool(true));
        roundtrip(Value::Float(1.5));
        for len in [0, 5, 31, 32, 255, 256, 70000] {
            roundtrip(Value::Str("é".repeat(len / 2) + &"x".repeat(len % 2)));
            roundtrip(Value::Array(vec![Value::Int(1); len.min(300)]));
        }
        roundtrip(Value::Map(vec![("mode".into(), "n".into())]));
        roundtrip(Value::Ext(1, vec![3]));
        roundtrip(Value::Bin(vec![1, 2, 3]));
    }
}
