use std::io;


#[derive(Debug, Clone)]
enum Genre {
    Roman,
    Science,
    Informatique,
    Histoire,
    Autre,
}

#[derive(Debug, Clone, PartialEq)]
enum Statut {
    Disponible,
    Emprunte,
}

#[derive(Debug, Clone)]
struct Livre {
    titre: String,
    auteur: String,
    annee: i32,
    pages: i32,
    genre: Genre,
    statut: Statut,
}


trait Affichable {
    fn afficher(&self);
}

impl Affichable for Livre {
    fn afficher(&self) {
        println!("-----------------");
        println!("Titre: {}", self.titre);
        println!("Auteur: {}", self.auteur);
        println!("Année: {}", self.annee);
        println!("Pages: {}", self.pages);

        let genre = match self.genre {
            Genre::Roman => "Roman",
            Genre::Science => "Science",
            Genre::Informatique => "Informatique",
            Genre::Histoire => "Histoire",
            Genre::Autre => "Autre",
        };

        let statut = match self.statut {
            Statut::Disponible => "Disponible",
            Statut::Emprunte => "Emprunté",
        };

        println!("Genre: {}", genre);
        println!("Statut: {}", statut);
    }
}

fn main() {
    let mut livres: Vec<Livre> = vec![
        Livre {
            titre: "Le Petit Prince".to_string(),
            auteur: "Saint-Exupéry".to_string(),
            annee: 1943,
            pages: 96,
            genre: Genre::Roman,
            statut: Statut::Disponible,
        },
        Livre {
            titre: "Thousand suplendid suns".to_string(),
            auteur: "Khaled Hossenni".to_string(),
            annee: 2021,
            pages: 400,
            genre: Genre::Informatique,
            statut: Statut::Emprunte,
        },
    ];

    loop {
        println!("\n=== Gestionnaire de bibliothèque ===");
        println!("1. Afficher tous les livres");
        println!("2. Ajouter un livre");
        println!("3. Rechercher un livre par titre");
        println!("4. Modifier le statut d'un livre");
        println!("5. Afficher les statistiques");
        println!("6. Quitter");

        println!("Votre choix: ");

        let mut choix = String::new();
        io::stdin().read_line(&mut choix).unwrap();

        match choix.trim() {
            "1" => afficher_livres(&livres),
            "2" => ajouter_livre(&mut livres),
            "3" => rechercher_livre(&livres),
            "4" => modifier_statut(&mut livres),
            "5" => afficher_statistiques(&livres),
            "6" => {
                println!("Fin du programme");
                break;
            }
            _ => println!("Option invalide"),
        }
    }
}

fn afficher_livres(livres: &Vec<Livre>) {
    if livres.is_empty() {
        println!("Aucun livre.");
        return;
    }

    for (i, livre) in livres.iter().enumerate() {
        println!("\nLivre #{}", i + 1);
        livre.afficher();
    }
}

fn ajouter_livre(livres: &mut Vec<Livre>) {
    let mut titre = String::new();

    println!("Titre:");
    io::stdin().read_line(&mut titre).unwrap();

    livres.push(Livre {
        titre: titre.trim().to_string(),
        auteur: "Inconnu".to_string(),
        annee: 2026,
        pages: 100,
        genre: Genre::Autre,
        statut: Statut::Disponible,
    });

    println!("Livre ajouté.");
}

fn rechercher_livre(livres: &Vec<Livre>) {
    let mut recherche = String::new();

    println!("Titre:");
    io::stdin().read_line(&mut recherche).unwrap();

    for livre in livres {
        if livre
            .titre
            .to_lowercase()
            .contains(&recherche.trim().to_lowercase())
        {
            livre.afficher();
            return;
        }
    }

    println!("Livre non trouvé.");
}


fn modifier_statut(livres: &mut Vec<Livre>) {
    afficher_livres(livres);

    let mut choix = String::new();

    println!("Numéro du livre:");
    io::stdin().read_line(&mut choix).unwrap();

    let index: usize = choix.trim().parse().unwrap_or(0);

    if index > 0 && index <= livres.len() {
        let livre = &mut livres[index - 1];

        match livre.statut {
            Statut::Disponible => livre.statut = Statut::Emprunte,
            Statut::Emprunte => livre.statut = Statut::Disponible,
        }

        println!("Statut modifié.");
    }
}

fn afficher_statistiques(livres: &Vec<Livre>) {
    println!("--- Statistiques ---");

    let total = livres.len();
    println!("Nombre total de livres: {}", total);

    let disponibles = livres
        .iter()
        .filter(|l| l.statut == Statut::Disponible)
        .count();

    let empruntes = livres
        .iter()
        .filter(|l| l.statut == Statut::Emprunte)
        .count();

    println!("Disponibles: {}", disponibles);
    println!("Empruntés: {}", empruntes);
}