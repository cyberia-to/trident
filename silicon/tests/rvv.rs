use nebu::Goldilocks;
use nox::{Order as NounId, Reduction as Order};
use trident_silicon::rvv::compile_to_rvv_parallel;

fn make_cell<const N: usize>(order: &mut Order<N>, left: NounId, right: NounId) -> NounId {
    order.pair(left, right).unwrap()
}

fn make_atom<const N: usize>(order: &mut Order<N>, v: u64) -> NounId {
    order.atom(Goldilocks::new(v)).unwrap()
}

fn make_formula<const N: usize>(order: &mut Order<N>, tag: u64, body: NounId) -> NounId {
    let t = make_atom(order, tag);
    make_cell(order, t, body)
}

fn make_binary<const N: usize>(
    order: &mut Order<N>,
    tag: u64,
    left: NounId,
    right: NounId,
) -> NounId {
    let body = make_cell(order, left, right);
    make_formula(order, tag, body)
}

#[test]
fn rvv_parallel_uses_mask_undisturbed_vsetvli() {
    let mut o = Order::<1024>::new();
    let ax2 = make_atom(&mut o, 2);
    let a0 = make_formula(&mut o, 0, ax2);
    let ax6 = make_atom(&mut o, 6);
    let a1 = make_formula(&mut o, 0, ax6);
    // Goldilocks field add (tag 5) emits masked vsub.vv ..., v0.t requiring mu
    let formula = make_binary(&mut o, 5, a0, a1);
    let asm = compile_to_rvv_parallel(&o, formula, 2).unwrap();
    assert!(asm.contains("nox_eval_parallel"));
    assert!(
        asm.contains("vsetvli t6, s0, e64, m1, ta, mu"),
        "parallel vsetvli must use mu"
    );
    assert!(
        !asm.contains("ta, ma"),
        "mask-agnostic policy corrupts inactive lanes on masked vadd/vsub"
    );
}
