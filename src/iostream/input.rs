use std::io::{self, Write};

pub fn get_input(prompt: &str) -> Result<String, io::Error> {
    let mut input = String::new();
    print!("[*] {}: ", prompt);
    io::stdout().flush()?;
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_owned())
}

pub fn get_i64(prompt: &str) -> Result<i64, io::Error> {
    let input = get_input(prompt)?.to_string();
    input
        .parse::<i64>()
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidInput, err))
}
