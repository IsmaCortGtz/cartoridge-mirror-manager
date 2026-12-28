use laravel::testing::prelude::*;

#[laravel::test]
async fn strict_security_headers_are_set_on_web_and_api_responses(app: Application) {
    for path in ["/", "/api/version"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header("x-frame-options", "DENY")
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("referrer-policy", "no-referrer")
            .assert_header_present("content-security-policy");
    }
}
