use fips::noise::{REPLAY_WINDOW_SIZE, ReplayWindow};

fn admit(window: &mut ReplayWindow, counter: u64) {
    assert!(window.check(counter), "contador recusado: {counter}");
    window.accept(counter);
}

#[test]
pub fn window_boundaries_and_duplicates() {
    assert_eq!(REPLAY_WINDOW_SIZE, 2048);
    let width = REPLAY_WINDOW_SIZE as u64;
    let mut window = ReplayWindow::new();
    admit(&mut window, 0);
    assert!(!window.check(0));
    admit(&mut window, width);
    assert!(!window.check(0));
    admit(&mut window, 1);
    assert!(!window.check(1));
    assert!(!window.check(0));
    assert!(window.check(width + 1));
}

#[test]
pub fn rejects_old_counter_after_large_advance() {
    let mut window = ReplayWindow::new();
    admit(&mut window, 0);
    admit(&mut window, REPLAY_WINDOW_SIZE as u64);
    admit(&mut window, (1u64 << 32) + 1);
    assert!(!window.check(0), "contador antigo aceito após avanço");
}

#[test]
pub fn large_advance_clears_previous_bits() {
    let mut window = ReplayWindow::new();
    admit(&mut window, 0);
    let high = (1u64 << 32) + 1;
    admit(&mut window, high);
    assert!(
        window.check(high - 1),
        "bitmap antigo permaneceu após avanço"
    );
    admit(&mut window, high - 1);
    assert!(!window.check(high - 1));
}

#[test]
pub fn excludes_terminal_counter() {
    let mut window = ReplayWindow::new();
    assert!(!window.check(u64::MAX));
    admit(&mut window, u64::MAX - 1);
    assert!(!window.check(u64::MAX));
    assert!(!window.check(u64::MAX - 1));
}

#[test]
pub fn report_pointer_width() {
    let bits = usize::BITS;
    let arch = std::env::consts::ARCH;
    eprintln!("P35 replay arch={arch} usize::BITS={bits}");
    if let Some(expected) = std::env::var_os("P35_EXPECT_TARGET_ARCH") {
        assert_eq!(expected, arch, "arquitetura de execução incorreta");
    }
    if let Some(expected) = std::env::var_os("P35_EXPECT_POINTER_WIDTH") {
        let expected = expected.to_str().expect("largura inválida");
        assert!(matches!(expected, "32" | "64"), "largura inválida");
        assert_eq!(expected, bits.to_string(), "alvo de execução incorreto");
    }
}
