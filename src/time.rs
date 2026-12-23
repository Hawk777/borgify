//! Time manipulation helpers.

use nix::libc;

/// Returns the current time as a `time_t`.
pub(crate) fn now() -> std::io::Result<libc::time_t> {
	// SAFETY: It is legal to pass a null pointer, in which case it just returns the value.
	let ret = unsafe { libc::time(std::ptr::null_mut()) };
	if ret == -1 {
		Err(std::io::Error::last_os_error())
	} else {
		Ok(ret)
	}
}

/// Converts a `time_t` to a broken-down time.
///
/// # Parameters
/// * `time` is the time to convert.
/// * `cvt` is the conversion function.
fn break_down(
	time: libc::time_t,
	cvt: unsafe extern "C" fn(*const libc::time_t, *mut libc::tm) -> *mut libc::tm,
) -> std::io::Result<libc::tm> {
	// SAFETY: libc structs can always be constructed zeroed.
	let mut out: libc::tm = unsafe { std::mem::zeroed() };
	// SAFETY: The pointers point at legitimate locations, and are not retained afterwards.
	let ret = unsafe { cvt(&raw const time, &raw mut out) };
	if ret.is_null() {
		Err(std::io::Error::last_os_error())
	} else {
		Ok(out)
	}
}

/// Converts a `time_t` to a broken-down time in UTC.
///
/// # Parameters
/// * `time` is the time to convert.
pub(crate) fn to_utc(time: libc::time_t) -> std::io::Result<libc::tm> {
	break_down(time, libc::gmtime_r)
}

/// Converts a `time_t` to a broken-down time in the local timezone.
///
/// # Parameters
/// * `time` is the time to convert.
pub(crate) fn to_local(time: libc::time_t) -> std::io::Result<libc::tm> {
	break_down(time, libc::localtime_r)
}

/// Converts a broken-down time to a string.
///
/// # Parameters
/// * `time` is the time to convert.
pub(crate) fn to_string(time: &libc::tm) -> std::io::Result<String> {
	static FMT_STRING: &std::ffi::CStr = c"%FT%T";

	let mut buf: Vec<u8> = Vec::with_capacity(32);
	let written = loop {
		// SAFETY: The pointers all point at what they are supposed to, whether strings, the tm, or
		// the buffer of proper size.
		let written = unsafe {
			libc::strftime(
				buf.as_mut_ptr().cast(),
				buf.capacity(),
				FMT_STRING.as_ptr(),
				&raw const *time,
			)
		};
		if written != 0 {
			break written;
		}
		buf.reserve(buf.capacity() * 2);
	};
	// SAFETY: strftime promises to have written to this many bytes in the buffer (plus one, for the
	// NUL, but we don’t care about that).
	unsafe { buf.set_len(written) };
	String::from_utf8(buf).map_err(|_| {
		std::io::Error::new(
			std::io::ErrorKind::InvalidData,
			"strftime returned non-UTF-8",
		)
	})
}

#[cfg(test)]
mod test {
	use super::*;

	/// Tests that the time conversion functions (except for [`to_local`], whose behaviour would be
	/// machine-specific) work properly.
	#[test]
	fn test_time_conversion() -> std::io::Result<()> {
		let tm = to_utc(1798133362)?;
		let s = to_string(&tm)?;
		assert_eq!(s, "2026-12-24T17:29:22");
		Ok(())
	}
}
