const VNC_BASE_PORT: u16 = 5900;

/// Parses a VNC address the way VNC viewers accept it:
/// `host` (display 0), `host:N` (display N, or port N when N >= 100),
/// `host::PORT`, with IPv6 hosts in brackets.
pub fn parse_vnc_address(input: &str) -> Result<(String, u16), String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("informe o endereço".into());
    }
    let (host, rest) = if let Some(after_bracket) = input.strip_prefix('[') {
        let (host, rest) =
            after_bracket.split_once(']').ok_or_else(|| "colchete do IPv6 não fechado".to_string())?;
        (host, rest)
    } else {
        match input.find(':') {
            Some(index) => (&input[..index], &input[index..]),
            None => (input, ""),
        }
    };
    if host.is_empty() {
        return Err("host vazio".into());
    }
    let port = if rest.is_empty() {
        VNC_BASE_PORT
    } else if let Some(port) = rest.strip_prefix("::") {
        port.parse().map_err(|_| format!("porta inválida: {port}"))?
    } else if let Some(display) = rest.strip_prefix(':') {
        let number: u16 = display.parse().map_err(|_| format!("display inválido: {display}"))?;
        if number < 100 { VNC_BASE_PORT + number } else { number }
    } else {
        return Err(format!("endereço inválido: {input}"));
    };
    Ok((host.to_string(), port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_viewer_address_forms() {
        assert_eq!(parse_vnc_address("10.12.3.1"), Ok(("10.12.3.1".into(), 5900)));
        assert_eq!(parse_vnc_address("pdv:1"), Ok(("pdv".into(), 5901)));
        assert_eq!(parse_vnc_address("pdv:5999"), Ok(("pdv".into(), 5999)));
        assert_eq!(parse_vnc_address("pdv::22"), Ok(("pdv".into(), 22)));
        assert_eq!(parse_vnc_address("[::1]:2"), Ok(("::1".into(), 5902)));
        assert!(parse_vnc_address("pdv:x").is_err());
        assert!(parse_vnc_address(" ").is_err());
    }
}
