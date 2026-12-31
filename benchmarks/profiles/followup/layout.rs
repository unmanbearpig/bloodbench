use direct_regex::PikeOp;
fn main() {
    let op = PikeOp::Ahead {
        mask: 64,
        inv: true,
        to: 9,
    };
    if let PikeOp::Ahead { mask, inv, to } = &op {
        let base = &op as *const _ as usize;
        println!(
            "Size={} align={} offsets mask={} inv={} to={}",
            size_of::<PikeOp>(),
            align_of::<PikeOp>(),
            mask as *const _ as usize - base,
            inv as *const _ as usize - base,
            to as *const _ as usize - base
        );
    }
}
