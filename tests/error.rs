use std::io;

use modwright::error::AppError;

#[test]
fn maps_error_variants_to_exit_codes_and_messages() {
    let user = AppError::user("bad input");
    assert_eq!(user.exit_code(), 1);
    assert_eq!(user.to_string(), "bad input");

    let env = AppError::env("missing jdk");
    assert_eq!(env.exit_code(), 2);
    assert_eq!(env.to_string(), "missing jdk");

    let io_err = AppError::io("foo.txt", io::Error::new(io::ErrorKind::NotFound, "gone"));
    assert_eq!(io_err.exit_code(), 3);
    assert_eq!(io_err.to_string(), "foo.txt: gone");

    let internal = AppError::internal("boom");
    assert_eq!(internal.exit_code(), 3);
    assert_eq!(internal.to_string(), "boom");

    let subprocess = AppError::subprocess("gradlew", 42);
    assert_eq!(subprocess.exit_code(), 42);
    assert_eq!(subprocess.to_string(), "gradlew exited with status 42");
}
