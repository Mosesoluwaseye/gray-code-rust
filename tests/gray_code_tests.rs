use gray_code_rust::generate_gray_code;

#[test]
fn handles_official_sample() {
    assert_eq!(
        generate_gray_code(2),
        vec!["00", "01", "11", "10"]
    );
}

#[test]
fn generates_one_bit_gray_code() {
    assert_eq!(
        generate_gray_code(1),
        vec!["0", "1"]
    );
}

#[test]
fn generates_all_codes_for_three_bits() {
    assert_eq!(generate_gray_code(3).len(), 8);
}

#[test]
fn all_codes_have_correct_length() {
    let codes = generate_gray_code(4);

    assert!(codes.iter().all(|code| code.len() == 4));
}

#[test]
fn all_codes_are_unique() {
    let codes = generate_gray_code(4);
    let unique: std::collections::HashSet<_> = codes.iter().collect();

    assert_eq!(codes.len(), unique.len());
}

#[test]
fn consecutive_codes_differ_by_one_bit() {
    let codes = generate_gray_code(4);

    for pair in codes.windows(2) {
        let differences = pair[0]
            .chars()
            .zip(pair[1].chars())
            .filter(|(a, b)| a != b)
            .count();

        assert_eq!(differences, 1);
    }
}

#[test]
fn generates_maximum_constraint() {
    let codes = generate_gray_code(16);

    assert_eq!(codes.len(), 65_536);
    assert!(codes.iter().all(|code| code.len() == 16));
}