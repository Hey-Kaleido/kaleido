//! The private channel between hook processes and Kaleido, found through one path on every system.
#[cfg(unix)]
pub use unix::connect;
#[cfg(unix)]
pub(crate) use unix::{Listener, Stream, greet};
#[cfg(windows)]
pub use windows::connect;
#[cfg(windows)]
pub(crate) use windows::{Listener, Stream, greet};

/// The path is a socket in a folder that only this user can open.
#[cfg(unix)]
mod unix {
    use std::{fs, io::{self, ErrorKind, Read, Write}, os::unix::{fs::PermissionsExt, net}, path::Path, sync::Arc, time::Duration};
    use tokio::net::{UnixListener, UnixStream};

    pub(crate) type Stream = UnixStream;

    pub(crate) struct Listener(UnixListener);

    impl Listener {
        /// Fails if another instance already listens.
        pub(crate) fn open(path: &Path) -> io::Result<Self> {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
                fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
            }
            if net::UnixStream::connect(path).is_ok() {
                return Err(io::Error::new(ErrorKind::AddrInUse, "another Kaleido is already listening"));
            }
            match fs::remove_file(path) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
            let listener = UnixListener::bind(path)?;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
            Ok(Self(listener))
        }

        pub(crate) async fn accept(&mut self) -> io::Result<Stream> {
            Ok(self.0.accept().await?.0)
        }

        /// Empty: the permissions of the folder already prove who listens.
        pub(crate) fn key(&self) -> Arc<str> {
            "".into()
        }
    }

    pub(crate) async fn greet(_: &mut Stream, _: &str) -> io::Result<()> {
        Ok(())
    }

    /// Reaches the Kaleido that listens on `path`.
    pub fn connect(path: &Path) -> io::Result<impl Read + Write + use<>> {
        let stream = net::UnixStream::connect(path)?;
        stream.set_write_timeout(Some(Duration::from_secs(2)))?;
        stream.set_read_timeout(Some(Duration::from_secs(290)))?;
        Ok(stream)
    }
}

/// The path is a file in the user's profile with the name of a random pipe and a key only its owner knows.
#[cfg(windows)]
mod windows {
    use super::proof;
    use std::{fs::{self, File}, io::{self, ErrorKind, Read, Write}, mem, os::windows::fs::OpenOptionsExt, path::Path, sync::Arc, thread, time::Duration};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    const SECURITY_IDENTIFICATION: u32 = 0x0001_0000;
    const ERROR_PIPE_BUSY: i32 = 231;

    pub(crate) type Stream = NamedPipeServer;

    pub(crate) struct Listener {
        next: NamedPipeServer,
        name: String,
        key: Arc<str>,
    }

    impl Listener {
        /// Fails if another instance already listens.
        pub(crate) fn open(path: &Path) -> io::Result<Self> {
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            if locate(path).and_then(|(name, _)| dial(&name)).is_ok() {
                return Err(io::Error::new(ErrorKind::AddrInUse, "another Kaleido is already listening"));
            }
            let name = format!(r"\\.\pipe\kaleido-{}", random()?);
            let key = random()?;
            // The default permissions let only this user write to the pipe or add instances of it.
            let next = ServerOptions::new().first_pipe_instance(true).create(&name)?;
            fs::write(path, format!("{name}\n{key}\n"))?;
            Ok(Self { next, name, key: key.into() })
        }

        pub(crate) async fn accept(&mut self) -> io::Result<Stream> {
            self.next.connect().await?;
            let next = ServerOptions::new().create(&self.name)?;
            Ok(mem::replace(&mut self.next, next))
        }

        /// Proves to a hook that this is the pipe its user opened.
        pub(crate) fn key(&self) -> Arc<str> {
            self.key.clone()
        }
    }

    pub(crate) async fn greet(stream: &mut Stream, key: &str) -> io::Result<()> {
        proof::give(stream, key).await
    }

    /// Reaches the Kaleido that listens on `path`.
    pub fn connect(path: &Path) -> io::Result<impl Read + Write + use<>> {
        let (name, key) = locate(path)?;
        let mut pipe = dial(&name)?;
        proof::ask(&mut pipe, &key)?;
        Ok(pipe)
    }

    fn locate(path: &Path) -> io::Result<(String, String)> {
        let text = fs::read_to_string(path)?;
        let mut lines = text.lines();
        let (Some(name), Some(key)) = (lines.next(), lines.next()) else { return Err(ErrorKind::InvalidData.into()) };
        Ok((name.into(), key.into()))
    }

    /// Waits a moment when every instance is taken: the next one is about to appear.
    fn dial(name: &str) -> io::Result<File> {
        let open = || File::options().read(true).write(true).security_qos_flags(SECURITY_IDENTIFICATION).open(name);
        for _ in 0..40 {
            match open() {
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY) => thread::sleep(Duration::from_millis(50)),
                outcome => return outcome,
            }
        }
        open()
    }

    fn random() -> io::Result<String> {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes).map_err(io::Error::other)?;
        Ok(format!("{:032x}", u128::from_ne_bytes(bytes)))
    }
}

/// Lets a hook check who listens before it says anything. Another user can guess neither the key nor ask for it.
#[cfg(any(windows, test))]
mod proof {
    use std::io::{self, ErrorKind, Read, Write};
    use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

    const HELLO: u8 = b'?';

    pub(super) async fn give(stream: &mut (impl AsyncRead + AsyncWrite + Unpin), key: &str) -> io::Result<()> {
        if stream.read_u8().await? != HELLO {
            return Err(ErrorKind::InvalidData.into());
        }
        stream.write_all(key.as_bytes()).await
    }

    pub(super) fn ask(stream: &mut (impl Read + Write), key: &str) -> io::Result<()> {
        stream.write_all(&[HELLO])?;
        let mut answer = vec![0; key.len()];
        stream.read_exact(&mut answer)?;
        if answer == key.as_bytes() { Ok(()) } else { Err(ErrorKind::PermissionDenied.into()) }
    }

    #[cfg(all(test, unix))]
    mod tests {
        use super::{ask, give};
        use std::{io::ErrorKind, os::unix::net::UnixStream};

        fn meet(real: &'static str, expected: &str) -> std::io::Result<()> {
            let (mut hook, server) = UnixStream::pair().unwrap();
            server.set_nonblocking(true).unwrap();
            let listening = std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
                runtime.block_on(async { give(&mut tokio::net::UnixStream::from_std(server).unwrap(), real).await })
            });
            let outcome = ask(&mut hook, expected);
            listening.join().unwrap().unwrap();
            outcome
        }

        #[test]
        fn a_hook_talks_only_to_who_knows_the_key() {
            assert!(meet("abc", "abc").is_ok());
            assert_eq!(meet("xyz", "abc").unwrap_err().kind(), ErrorKind::PermissionDenied);
        }
    }
}
