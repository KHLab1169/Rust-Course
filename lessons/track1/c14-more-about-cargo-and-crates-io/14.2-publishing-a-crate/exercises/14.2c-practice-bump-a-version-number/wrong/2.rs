pub fn bump(version: &str, part: &str) -> Result<String, String> {
    let invalid = || format!("invalid version: {version}");
    let nums: Vec<u64> = version
        .split('.')
        .map(|p| p.parse::<u64>().map_err(|_| invalid()))
        .collect::<Result<_, _>>()?;
    let [major, minor, patch] = nums[..] else {
        return Err(invalid());
    };
    let (major, minor, patch) = match part {
        "major" => (major + 1, minor, patch),
        "minor" => (major, minor + 1, 0),
        "patch" => (major, minor, patch + 1),
        other => return Err(format!("unknown part: {other}")),
    };
    Ok(format!("{major}.{minor}.{patch}"))
}
