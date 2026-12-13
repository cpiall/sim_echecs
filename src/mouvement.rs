use std::num::NonZeroI32;

use crate::{
    pieces::{Couleur, Piece, SortePiece},
    plateau::Plateau,
};

#[derive(PartialEq, Eq)]
pub enum Roque {
    PetitRoqueBlanc,
    GrandRoqueBlanc,
    PetitRoqueNoir,
    GrandRoqueNoir,
}

#[derive(PartialEq, Eq)]
pub struct Mouvement {
    pub piece: Piece,
    pub case_depart: (i32, i32),
    pub case_arrivee: (i32, i32),
    pub prise_en_passant: Option<(i32, i32)>,
    pub promotion: Option<SortePiece>,
    pub roque: Option<Roque>,
    pub capture: Option<Piece>,
}

fn existence_case (i : i32, j : i32) -> bool {
    i<=7 && i>=0 && j<=7 && j>=0
}


pub fn mouvements_possibles_piece(piece: Piece, position: (i32, i32), plat: &Plateau) -> Vec<Mouvement> {
    let (i, j) = position;
    let mut mouvements_possibles = Vec::new();
    let joueur = if piece.couleur == Couleur::Blanc {
        1
    } else {
        -1
    };
    //pion
    // TODO : capture et prise en passant, echec
    if piece.sorte == SortePiece::Pion {
        if i != 7 && i != 0 {
            //Avancer
            if plat.board[(i as i32 + joueur) as usize][j as usize] == None {
                if (joueur == 1 && i != 6) || (joueur == -1 && i != 1) {
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + joueur, j),
                        prise_en_passant: None,
                        promotion: None,
                        roque: None,
                        capture: None,
                    })
                } else {
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + joueur, j),
                        prise_en_passant: None,
                        promotion: Some(SortePiece::Dame),
                        roque: None,
                        capture: None, 
                    });
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + joueur, j),
                        prise_en_passant: None,
                        promotion: Some(SortePiece::Tour),
                        roque: None,
                        capture: None, 
                    });
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + joueur, j),
                        prise_en_passant: None,
                        promotion: Some(SortePiece::Fou),
                        roque: None,
                        capture: None
                    });
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + joueur, j),
                        prise_en_passant: None,
                        promotion: Some(SortePiece::Cavalier),
                        roque: None,
                        capture: None, 
                    })
                };
                if (i == 1 && plat.board[3][j as usize] == None) || (i == 6 && plat.board[4][j as usize] == None) {
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i + 2 * joueur, j),
                        prise_en_passant: None,
                        promotion: None,
                        roque: None,
                        capture: None,
                    })
                }
            }
        }
    }
    else if piece.sorte == SortePiece::Cavalier {
        for x in [-1,1] { 
            for y in [-2,2] {
                if existence_case(i+x, j+y) && 
                match plat.board[(i+x) as usize][(j+y) as usize] {
                                    None => true,
                                    Some(p) => piece.couleur != p.couleur
                                }
                {
                    mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i+x,j+y),
                        prise_en_passant: None,
                        promotion: None,
                        roque: None,
                        capture: plat.board[(i+x) as usize][(j+y) as usize],
                    })
                };
                if existence_case(i+y, j+x) &&
                match plat.board[(i+y) as usize][(j+x) as usize] {
                                    None => true,
                                    Some(p) => piece.couleur != p.couleur
                                }
                    {mouvements_possibles.push(Mouvement {
                        piece,
                        case_depart: (i, j),
                        case_arrivee: (i+y,j+x),
                        prise_en_passant: None,
                        promotion: None,
                        roque: None,
                        capture: plat.board[(i+y) as usize][(j+x) as usize],
                    })
                }
            }
        }
    }
    mouvements_possibles
}

pub fn mouvements_possibles(plat: &Plateau) -> Vec<Mouvement> {
    let mut mouvements_possibles = Vec::new();
    let joueur: i32 = if plat.joueur == Couleur::Blanc {
        1
    } else {
        -1
    };
    for i in 0..8 {
        for j in 0..8 {
            if plat.board[i][j] != None {
                let piece = plat.board[i][j].unwrap() ;
                if piece.couleur == plat.joueur {
                    //pion
                    // TODO : capture et prise en passant, echec
                    if piece.sorte == SortePiece::Pion {
                        if i != 7 && i != 0 {
                            //Avancer
                            if plat.board[(i as i32 + joueur) as usize][j] == None {
                                if (joueur == 1 && i != 6) || (joueur == -1 && i != 1) {
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: None,
                                        roque: None,
                                        capture: None,
                                    })
                                } else {
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: Some(SortePiece::Dame),
                                        roque: None,
                                        capture: None, 
                                    });
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: Some(SortePiece::Tour),
                                        roque: None,
                                        capture: None, 
                                    });
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: Some(SortePiece::Fou),
                                        roque: None,
                                        capture: None
                                    });
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: Some(SortePiece::Cavalier),
                                        roque: None,
                                        capture: None, 
                                    })
                                };
                                if (i == 1 && plat.board[3][j] == None) || (i == 6 && plat.board[4][j] == None) {
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32 + 2 * joueur, j as i32),
                                        prise_en_passant: None,
                                        promotion: None,
                                        roque: None,
                                        capture: None,
                                    })
                                }
                            }
                        }
                    }
                    else if piece.sorte == SortePiece::Cavalier {
                        for x in [-1,1] { 
                            for y in [-2,2] {
                                if existence_case(i as i32 +x, j as i32 +y) && 
                                match plat.board[(i as i32+x) as usize][(j as i32+y) as usize] {
                                    None => true,
                                    Some(p) => piece.couleur != p.couleur
                                }
                                {
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32+x,j as i32+y),
                                        prise_en_passant: None,
                                        promotion: None,
                                        roque: None,
                                        capture: plat.board[(i as i32+x) as usize][(j as i32+y) as usize],
                                    })
                                };
                                if existence_case(i as i32+y, j as i32+x) && 
                                match plat.board[(i as i32+y) as usize][(j as i32+x) as usize] {
                                    None => true,
                                    Some(p) => piece.couleur != p.couleur
                                }
                                {
                                    mouvements_possibles.push(Mouvement {
                                        piece,
                                        case_depart: (i as i32, j as i32),
                                        case_arrivee: (i as i32+y,j as i32+x),
                                        prise_en_passant: None,
                                        promotion: None,
                                        roque: None,
                                        capture: plat.board[(i as i32+y) as usize][(j as i32+x) as usize],
                                    })
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    mouvements_possibles
}

pub fn nombre_etats_possibles (n : i32, plat: &mut Plateau) -> i32 {
    match n {
        0 => 1, 
        l => {let mut compteur = 0;
                    let mouvements_possible = mouvements_possibles(plat); 
                    if mouvements_possible.len()==0 {compteur = compteur + 1};
                        for mvm in mouvements_possible {
                            plat.update(&mvm);
                            compteur = compteur + nombre_etats_possibles(l-1, plat);
                            plat.coup_inverse(&mvm);
                        }
                    compteur
                    } 
                }
}
