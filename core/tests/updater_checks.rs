//! The C# Money Grove's UpdaterTests, as far as they go without going online.

use moneygrove_core::updater::*;

#[test]
fn updates() {
    let info = read_info(r#"{"Version":"0.8.0","Notes":"Sharing.","InstallerUrl":"https://example.com/x.exe","Sha256":"ABC"}"#).unwrap();
    assert_eq!(info.version, "0.8.0");
    assert!(read_info(r#"{"Version":"0.8.0"}"#).is_none(), "an update file without an installer isn't used");
    assert!(read_info("not json").is_none());
    assert!(is_newer("0.8.0", "0.7.0") && is_newer("1.0", "0.9.9") && is_newer("0.7.10", "0.7.9"));
    assert!(!is_newer("0.7.0", "0.7.0") && !is_newer("0.7", "0.7.0") && !is_newer("0.6.9", "0.7.0") && !is_newer("garbage", "0.7.0"));
    assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    assert!(fingerprint_matches(b"abc", " BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD ") && !fingerprint_matches(b"abd", "ba7816bf"));
    assert!(is_https("HTTPS://github.com/x") && !is_https("http://github.com/x"));
}
