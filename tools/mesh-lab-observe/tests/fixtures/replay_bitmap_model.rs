use super::conformance::ReplayState;

const WINDOW: u64 = 2048;
const WORDS: usize = 32;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    None,
    Check,
    Advance,
    OldAccept,
}

pub struct Bitmap {
    highest: Option<u64>,
    words: [u64; WORDS],
    fault: Fault,
}

impl Bitmap {
    pub fn new(fault: Fault) -> Self {
        Self {
            highest: None,
            words: [0; WORDS],
            fault,
        }
    }

    fn get(words: &[u64; WORDS], bit: usize) -> bool {
        words[bit / 64] & (1u64 << (bit % 64)) != 0
    }

    fn set(&mut self, bit: usize) {
        self.words[bit / 64] |= 1u64 << (bit % 64);
    }

    fn distance(&self, value: u64, fault: Fault) -> u64 {
        if self.fault == fault {
            u64::from(value as u32)
        } else {
            value
        }
    }
}

impl ReplayState for Bitmap {
    fn check(&self, counter: u64) -> bool {
        match self.highest {
            None => true,
            Some(highest) if counter > highest => true,
            Some(highest) => {
                let distance = self.distance(highest - counter, Fault::Check);
                distance < WINDOW && !Self::get(&self.words, distance as usize)
            }
        }
    }

    fn accept(&mut self, counter: u64) {
        let Some(highest) = self.highest else {
            self.highest = Some(counter);
            self.set(0);
            return;
        };
        if counter > highest {
            let shift = self.distance(counter - highest, Fault::Advance);
            let previous = self.words;
            self.words = [0; WORDS];
            if shift < WINDOW {
                for bit in 0..(WINDOW as usize - shift as usize) {
                    if Self::get(&previous, bit) {
                        self.set(bit + shift as usize);
                    }
                }
            }
            self.highest = Some(counter);
            self.set(0);
        } else {
            let distance = self.distance(highest - counter, Fault::OldAccept);
            if distance < WINDOW {
                self.set(distance as usize);
            }
        }
    }
}
