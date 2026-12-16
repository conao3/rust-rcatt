use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut reader = io::stdin().lock();
    let mut writer = io::stdout().lock();

    match io::copy(&mut reader, &mut writer).and_then(|_| writer.flush()) {
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}
