/// Generates a Gray code sequence for n bits.
pub fn generate_gray_code(n: usize) -> Vec<String> {
    let total = 1 << n;
    let mut result = Vec::with_capacity(total);

    for i in 0..total {
        let gray = i ^ (i >> 1);

        result.push(format!("{:0width$b}", gray, width = n));
    }

    result
}