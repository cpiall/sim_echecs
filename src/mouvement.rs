use crate::{
    pieces::{Couleur, Piece, SortePiece},
    plateau::{Plateau, affichage},
};

#[derive(PartialEq, Eq, Debug)]
pub enum Roque {
    PetitRoqueBlanc,
    GrandRoqueBlanc,
    PetitRoqueNoir,
    GrandRoqueNoir,
}

#[derive(PartialEq, Eq, Debug)]
pub struct Mouvement {
    pub piece: Piece,
    pub case_depart: (i32, i32),
    pub case_arrivee: (i32, i32),
    pub prise_en_passant: Option<(i32, i32)>,
    pub promotion: Option<SortePiece>,
    pub roque: Option<Roque>,
    pub capture: Option<Piece>,
}

fn existence_case(i: i32, j: i32) -> bool {
    i <= 7 && i >= 0 && j <= 7 && j >= 0
}

pub fn mouvements_possibles_piece(
    piece: Piece,
    position: (i32, i32),
    plat: &Plateau,
    mouvements_possibles: &mut Vec<Mouvement>,
) {
    let (i, j) = position;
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
            if plat.case(i + joueur, j) == None {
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
                } else if (joueur == 1 && i == 6) || (joueur == -1 && i == 1) {
                    mouvements_possibles.extend(
                        [
                            SortePiece::Cavalier,
                            SortePiece::Dame,
                            SortePiece::Tour,
                            SortePiece::Fou,
                        ]
                        .map(|x: SortePiece| Mouvement {
                            piece,
                            case_depart: (i, j),
                            case_arrivee: (i + joueur, j),
                            prise_en_passant: None,
                            promotion: Some(x),
                            roque: None,
                            capture: None,
                        }),
                    )
                };

                if (i == 1 && plat.case(3, j) == None) || (i == 6 && plat.case(4, j) == None) {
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
    } else if piece.sorte == SortePiece::Cavalier {
        for (x, y) in [
            (1, 2),
            (1, -2),
            (-1, 2),
            (-1, -2),
            (2, 1),
            (2, -1),
            (-2, 1),
            (-2, -1),
        ] {
            if plat.case_acc(i + x, j + y, piece.couleur) {
                mouvements_possibles.push(Mouvement {
                    piece,
                    case_depart: (i, j),
                    case_arrivee: (i + x, j + y),
                    prise_en_passant: None,
                    promotion: None,
                    roque: None,
                    capture: plat.case(i + x, j + y),
                })
            };
        }
    }
}

pub fn mouvements_possibles(plat: &Plateau) -> Vec<Mouvement> {
    let mut mouvements_possibles: Vec<Mouvement> = Vec::new();
    let joueur: i32 = if plat.joueur == Couleur::Blanc { 1 } else { -1 };
    for i in 0..8i32 {
        for j in 0..8i32 {
            if plat.case(i, j) != None {
                let piece = plat.case(i, j).unwrap();
                if piece.couleur == plat.joueur {
                    mouvements_possibles_piece(piece, (i, j), plat, &mut mouvements_possibles);
                }
            }
        }
    }

    mouvements_possibles
}

pub fn nombre_etats_possibles(n: i32, plat: &mut Plateau) -> i32 {
    match n {
        0 => {
            1
        }
        l => {
            let mut compteur = 0;
            let mouvements_possible = mouvements_possibles(plat);
            if mouvements_possible.len() == 0 {
                compteur = compteur + 1
            };
            for mvm in mouvements_possible {
                plat.update(&mvm);
                compteur = compteur + nombre_etats_possibles(l - 1, plat);
                plat.coup_inverse(&mvm);
            }
            compteur
        }
    }
}
