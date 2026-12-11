use crate::pieces::correspondance;
use crate::pieces::{Couleur, Sortepiece, Piece};

pub struct Plateau {
board : [[Piece; 8]; 8], 
joueur : Couleur,
possibilité_roque : [bool; 4],
prise_en_passant : (bool, (i32, i32)),
morts : Vec<Piece>,
echec : [bool; 2],
nb_coup_depuis_derniere_prise : i32}

impl Plateau {
    pub fn nouveau() -> Self {
        let board:[[Piece; 8]; 8] = [
            [
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Tour}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Cavalier}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Fou}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Dame}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Roi}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Fou}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Cavalier}, 
                Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Tour}
            ],
            [Piece {couleur : Couleur::Blanc, sorte : Sortepiece::Pion}; 8],
            [Piece {couleur : Couleur::None, sorte : Sortepiece::None}; 8],
            [Piece {couleur : Couleur::None, sorte : Sortepiece::None}; 8],
            [Piece {couleur : Couleur::None, sorte : Sortepiece::None}; 8],
            [Piece {couleur : Couleur::None, sorte : Sortepiece::None}; 8],
            [Piece {couleur : Couleur::Noir, sorte : Sortepiece::Pion}; 8],
            [
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Tour}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Cavalier}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Fou}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Dame}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Roi}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Fou}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Cavalier}, 
                Piece {couleur : Couleur::Noir, sorte : Sortepiece::Tour}
            ],
        ];

        Self {
            board,
            joueur: Couleur::Blanc,
            possibilité_roque: [true; 4],
            prise_en_passant: (false, (-1, -1)),
            morts: Vec::new(),
            echec: [false, false],
            nb_coup_depuis_derniere_prise: 0,
        }
    }
}

pub fn affichage (plat :  &Plateau) {
    println!("  _______________________________________ ");
    for i in 0..4 {
        let x0 = correspondance(plat.board[i][0]);
        let x1 = correspondance(plat.board[i][1]);
        let x2 = correspondance(plat.board[i][2]);
        let x3 = correspondance(plat.board[i][3]);
        let x4 = correspondance(plat.board[i][4]);
        let x5 = correspondance(plat.board[i][5]);
        let x6 = correspondance(plat.board[i][6]);
        let x7 = correspondance(plat.board[i][7]);  
        println!(" ||||||||      ||||||||      ||||||||      ||||||||      |");
        println!(" |||{x0}|||  {x1}  |||{x2}|||  {x3}  |||{x4}|||  {x5}  |||{x6}|||  {x7}  |",);
        println!(" ||||||||______||||||||______||||||||______||||||||______|"); 
        let x0 = correspondance(plat.board[i+1][0]);
        let x1 = correspondance(plat.board[i+1][1]);
        let x2 = correspondance(plat.board[i+1][2]);
        let x3 = correspondance(plat.board[i+1][3]);
        let x4 = correspondance(plat.board[i+1][4]);
        let x5 = correspondance(plat.board[i+1][5]);
        let x6 = correspondance(plat.board[i+1][6]);
        let x7 = correspondance(plat.board[i+1][7]);  
        println!(" ||||||||      ||||||||      ||||||||      ||||||||      |");
        println!(" |||{x0}|||  {x1}  |||{x2}|||  {x3}  |||{x4}|||  {x5}  |||{x6}|||  {x7}  |",);
        println!(" ||||||||______||||||||______||||||||______||||||||______|")
    }
}

