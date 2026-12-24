//! Generation of random bytes.

/// Fills a byte buffer with random bytes.
///
/// # Parameters
/// * `buf` is the buffer to fill.
pub(crate) fn get_random(mut buf: &mut [u8]) -> std::io::Result<()> {
	while !buf.is_empty() {
		// SAFETY: getrandom() takes a pointer and length, writes into the buffer, and does nothing
		// further after returning.
		let buf_len = buf.len();
		let ret = unsafe { nix::libc::getrandom(buf.as_mut_ptr().cast(), buf_len, 0) };
		let Ok(written) = usize::try_from(ret) else {
			return Err(std::io::Error::last_os_error());
		};
		buf = &mut buf[written..];
	}
	Ok(())
}
