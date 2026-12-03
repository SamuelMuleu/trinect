use crate::i18n::t;

const VNC_BASE_PORT: u16 = 5900;

/// Parses a VNC address the way VNC viewers accept it:
/// `host` (display 0), `host:N` (display N, or port N when N >= 100),
/// `host::PORT`, with IPv6 hosts in brackets.
pub fn parse_vnc_address(input: &str) -> Result<(String, u16), String> {
    let input = input.trim();
    if input.is_empty() {
        return Err(t!("address-missing"));
    }
    let (host, rest) = if let Some(after_bracket) = input.strip_prefix('[') {
        let (host, rest) = after_bracket.split_once(']').ok_or_else(|| t!("address-unclosed-bracket"))?;
        (host, rest)
    } else {
        match input.find(':') {
            Some(index) => (&input[..index], &input[index..]),
            None => (input, ""),
        }
    };
    if host.is_empty() {
        return Err(t!("address-empty-host"));
    }
    let port = if rest.is_empty() {
        VNC_BASE_PORT
    } else if let Some(port) = rest.strip_prefix("::") {
        port.parse().map_err(|_| t!("address-invalid-port", port = port))?
    } else if let Some(display) = rest.strip_prefix(':') {
        let number: u16 = display.parse().map_err(|_| t!("address-invalid-display", display = display))?;
        if number < 100 { VNC_BASE_PORT + number } else { number }
    } else {
        return Err(t!("address-invalid", input = input));
    };
    Ok((host.to_string(), port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_viewer_address_forms() {
        assert_eq!(parse_vnc_address("198.51.100.31"), Ok(("198.51.100.31".into(), 5900)));
        assert_eq!(parse_vnc_address("web01:1"), Ok(("web01".into(), 5901)));
        assert_eq!(parse_vnc_address("web01:5999"), Ok(("web01".into(), 5999)));
        assert_eq!(parse_vnc_address("web01::22"), Ok(("web01".into(), 22)));
        assert_eq!(parse_vnc_address("[::1]:2"), Ok(("::1".into(), 5902)));
        assert!(parse_vnc_address("web01:x").is_err());
        assert!(parse_vnc_address(" ").is_err());
    }
}
