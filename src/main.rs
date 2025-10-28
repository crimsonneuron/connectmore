
struct Board {
   red_bb: u64,
   yellow_bb: u64,
    red_to_move: bool,
}

impl Board {
     //fn movegen(&self) -> Vec<Board> {
         //let occupied_board = self.red_bb & self.yellow_bb;
         //
 //
     //}
 //}
}
fn main() {
    println!("Hello, world!");
    let x: u64 = 32;
    let y: u64 = x <<8;
    print_as_bitboard(0xFFFF010101010101);
}

fn print_as_bitboard(x: u64) {
    for row in x.to_be_bytes() {
        println!("{:08b}", row)
    }
}
