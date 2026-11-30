module netutil

pub const min_port = u16(1)
pub const max_port = u16(65535)
pub const ephemeral_start = u16(49152)

pub struct Endpoint {
pub:
	host string
	port u16
}

pub fn new_endpoint(host string, port u16) Endpoint {
	return Endpoint{
		host: host
		port: port
	}
}

pub fn (e Endpoint) str() string {
	return '${e.host}:${e.port}'
}

pub fn parse_port(raw string) !u16 {
	trimmed := raw.trim_space()
	if trimmed.len == 0 {
		return error('empty port string')
	}
	port := trimmed.int()
	if port < int(min_port) || port > int(max_port) {
		return error('port out of range: ${port}')
	}
	return u16(port)
}

pub fn is_ephemeral(port u16) bool {
	return port >= ephemeral_start
}
