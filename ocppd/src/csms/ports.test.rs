use super::*;

#[test]
fn given_the_kernel_port_range_file_when_read_then_low_and_high() {
    let text = "32768\t60999\n";

    let read = range(text);

    assert_eq!(read, Some((32768, 60999)));
}

#[test]
fn given_a_malformed_port_range_file_when_read_then_none() {
    let text = "60999\t32768\n";

    let read = range(text);

    assert_eq!(read, None);
}

#[test]
fn given_turns_in_order_when_sliced_then_consecutive_64_port_slices_wrapping_at_the_end() {
    let turns = [0, 1, 2];

    let slices: Vec<(u32, u32)> = turns
        .map(|turn| slice((1000, 1191), turn))
        .map(|value| (value & 0xffff, value >> 16))
        .to_vec();

    assert_eq!(slices, vec![(1000, 1063), (1064, 1127), (1128, 1191)]);
}

#[test]
fn given_a_range_smaller_than_a_slice_when_sliced_then_the_whole_range() {
    let turn = 5;

    let value = slice((1000, 1009), turn);

    assert_eq!((value & 0xffff, value >> 16), (1000, 1009));
}
