pub fn validate_strong_password(password: &str) -> Result<(), &'static str> {
    if password.chars().count() < 12 {
        return Err("Password must be at least 12 characters long.");
    }
    if !password.chars().any(|c| c.is_ascii_lowercase()) {
        return Err("Password must contain at least one lowercase letter.");
    }
    if !password.chars().any(|c| c.is_ascii_uppercase()) {
        return Err("Password must contain at least one uppercase letter.");
    }
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err("Password must contain at least one number.");
    }
    if !password
        .chars()
        .any(|c| !c.is_ascii_alphanumeric() && !c.is_whitespace())
    {
        return Err("Password must contain at least one special character.");
    }
    Ok(())
}
