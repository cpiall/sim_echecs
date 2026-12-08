mod pieces;
use pieces::correspondance;
use pieces::{Couleur, Sortepiece, Piece};

pub struct Plateau {
board : [[Piece; 8]; 8], 
joueur : Couleur,
possibilité_roque : [bool; 4],
prise_en_passant : (bool, (i32, i32)),
morts : Vec<Piece>,
echec : [Bool; 2],
nb_coup_depuis_derniere_prise : 0}

pub fn affichage (plat :  mut Plateau) {
    println!("  _______________________________________ ");
    for _ in 0..8 {
        println!(" |    |    |    |    |    |    |    |    |");
        println!(" |____|____|____|____|____|____|____|____|")
    }
}

