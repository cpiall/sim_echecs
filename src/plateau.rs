use crate::mouvement::Mouvement;
use crate::pieces::correspondance;
use crate::pieces::{Couleur, Piece, SortePiece};

#[derive(Debug)]
pub struct Plateau {
    pub board: [[Option<Piece>; 8]; 8],
    pub joueur: Couleur,
    pub possibilité_roque: [bool; 4],
    pub prise_en_passant: (bool, (i32, i32)),
    pub morts: Vec<Piece>,
    pub echec: [bool; 2],
    pub nb_coup_depuis_derniere_prise: i32,
}

impl Plateau {
    pub fn nouveau() -> Self {
        let board: [[Option<Piece>; 8]; 8] = [
            [
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Tour,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Cavalier,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Fou,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Dame,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Roi,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Fou,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Cavalier,
                }),
                Some(Piece {
                    couleur: Couleur::Blanc,
                    sorte: SortePiece::Tour,
                }),
            ],
            [Some(Piece {
                couleur: Couleur::Blanc,
                sorte: SortePiece::Pion,
            }); 8],
            [None; 8],
            [None; 8],
            [None; 8],
            [None; 8],
            [Some(Piece {
                couleur: Couleur::Noir,
                sorte: SortePiece::Pion,
            }); 8],
            [
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Tour,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Cavalier,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Fou,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Dame,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Roi,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Fou,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Cavalier,
                }),
                Some(Piece {
                    couleur: Couleur::Noir,
                    sorte: SortePiece::Tour,
                }),
            ],
        ];

        Self {
            board,
            joueur: Couleur::Blanc,
            possibilité_roque: [true; 4], // petit blanc, grand blanc, petit noir, grand noir
            prise_en_passant: (false, (-1, -1)),
            morts: Vec::new(),
            echec: [false, false],
            nb_coup_depuis_derniere_prise: 0,
        }
    }

    pub fn update(&mut self, mvm: &Mouvement) {
        if mvm.roque == None {
            let (i0, j0) = mvm.case_depart;
            let (i1, j1) = mvm.case_arrivee;
            self.board[i0 as usize][j0 as usize] = None;
            self.board[i1 as usize][j1 as usize] = match mvm.promotion {
                None => Some(mvm.piece),
                Some(sorte) => Some(Piece {
                    couleur: mvm.piece.couleur,
                    sorte,
                }),
            };
            if mvm.capture != None {
                self.morts.push(mvm.capture.unwrap());
            };
            self.joueur = match self.joueur {
                Couleur::Noir => Couleur::Blanc,
                Couleur::Blanc => Couleur::Noir,
            }
            // TODO : roque, prise en passant, echec et nb de coups depuis la derniere prise
        }
    }

    pub fn coup_inverse(&mut self, mvm: &Mouvement) {
        if mvm.roque == None {
            let (i0, j0) = mvm.case_depart;
            let (i1, j1) = mvm.case_arrivee;
            self.board[i0 as usize][j0 as usize] = Some(mvm.piece);
            self.board[i1 as usize][j1 as usize] = mvm.capture;
            if mvm.capture != None {
                self.morts.pop();
            };
            self.joueur = match self.joueur {
                Couleur::Noir => Couleur::Blanc,
                Couleur::Blanc => Couleur::Noir,
            }
            // TODO : roque, prise en passant, echec et nb de coups depuis la derniere prise
        }
    }

    pub fn case(&self, i: i32, j: i32) -> Option<Piece> {
        if i < 0 || i > 7 || j < 0 || j > 7 {
            None
        } else {
            self.board[i as usize][j as usize]
        }
    }

    pub fn case_acc(&self, i: i32, j: i32, joueur: Couleur) -> bool {
        i >= 0
            && i <= 7
            && j >= 0
            && j <= 7
            && match self.case(i, j) {
                None => true,
                Some(x) => x.couleur != joueur,
            }
    }
}

pub fn affichage(plat: &Plateau) {
    println!("  ______________________________________________________ ");
    for i in 0..4 {
        let x0 = correspondance(plat.board[2 * i][0]);
        let x1 = correspondance(plat.board[2 * i][1]);
        let x2 = correspondance(plat.board[2 * i][2]);
        let x3 = correspondance(plat.board[2 * i][3]);
        let x4 = correspondance(plat.board[2 * i][4]);
        let x5 = correspondance(plat.board[2 * i][5]);
        let x6 = correspondance(plat.board[2 * i][6]);
        let x7 = correspondance(plat.board[2 * i][7]);
        println!(" ||||||||      ||||||||      ||||||||      ||||||||      |");
        println!(" |||{x0}|||  {x1}  |||{x2}|||  {x3}  |||{x4}|||  {x5}  |||{x6}|||  {x7}  |",);
        println!(" ||||||||______||||||||______||||||||______||||||||______|");
        let x0 = correspondance(plat.board[2 * i + 1][0]);
        let x1 = correspondance(plat.board[2 * i + 1][1]);
        let x2 = correspondance(plat.board[2 * i + 1][2]);
        let x3 = correspondance(plat.board[2 * i + 1][3]);
        let x4 = correspondance(plat.board[2 * i + 1][4]);
        let x5 = correspondance(plat.board[2 * i + 1][5]);
        let x6 = correspondance(plat.board[2 * i + 1][6]);
        let x7 = correspondance(plat.board[2 * i + 1][7]);
        println!(" |      ||||||||      ||||||||      ||||||||      ||||||||");
        println!(" |  {x0}  |||{x1}|||  {x2}  |||{x3}|||  {x4}  |||{x5}|||  {x6}  |||{x7}|||",);
        println!(" |______||||||||______||||||||______||||||||______||||||||")
    }
}
