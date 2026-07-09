pub struct Customer {
    _name: String,
    _rentals: Vec<Rental>,
}

pub const REGULAR: i32 = 0;
pub const NEW_RELEASE: i32 = 1;
pub const CHILDRENS: i32 = 2;

impl Customer {
    pub fn new(name: String) -> Customer {
        Customer { _name: name, _rentals: Vec::new() }
    }

    pub(crate) fn add_rental(&self, rental: Rental) -> Customer {
        let mut rentals = Vec::from(self._rentals.clone());
        rentals.push(rental);
        Customer {
            _name: self._name.clone(),
            _rentals: rentals,
        }
    }

    pub fn statement(&self) -> String {
        let mut total_amount = 0.0;
        let mut frequent_renter_points = 0;
        let mut rental_lines = Vec::new();

        // Phase 1: Calculer tous les totaux et collecter les données de ligne
        for each in self._rentals.clone() {
            // Utilisation des fonctions séparées pour le calcul (Séparation des préoccupations)
            // Appel à la méthode déplacée sur Rental
            let cost = each.calculate_cost(); 
            let points = Self::calculate_points(&each);

            // Accumuler les totaux et stocker les données de ligne
            total_amount += cost;
            frequent_renter_points += points;
            rental_lines.push(format!("\t{}\t{:.2}", each.get_movie().get_title(), cost));
        }

        // Phase 2: Construire la chaîne de rapport finale (Présentation)
        let mut result = format!("Rental Record for {}\n\n", self.get_name()); // Trois sauts de ligne pour correspondre au test

        for line in rental_lines {
            result.push_str(&format!("\n{}", line).as_str());
        }

        // Ajouter les lignes de pied de page, en respectant l'espacement du test
        result.push_str(&format!("\nAmount owed is {:.2}\n", total_amount).as_str());
        result.push_str(&format!("You earned {} frequent renter points\n", frequent_renter_points));

        result
    }

    // --- LOGIQUE DE CALCUL DES POINTS (POINT CALCULATION) ---
    fn calculate_points(rental: &Rental) -> i32 {
        let mut points = 0;
        points += 1; // Point de base pour toute location
        // Bonus pour une location NEW_RELEASE de plus d'un jour
        if (rental.get_movie().get_price_code() == NEW_RELEASE) && rental.get_days_rented() > 1 {
            points += 1
        }
        points
    }

    fn get_name(&self) -> String {
        self._name.clone()
    }
}

#[derive(Clone)]
pub struct Rental {
    _movie: Movie,
    _days_rented: i32,
}

impl Rental {
    pub(crate) fn get_days_rented(&self) -> i32 {
        self._days_rented
    }

    pub(crate) fn get_movie(&self) -> Movie {
        self._movie.clone()
    }

    pub(crate) fn new(movie: Movie, day_rented: i32) -> Rental {
        Rental { _movie: movie, _days_rented: day_rented }
    }

    // --- NOUVELLE MÉTHODE : CALCUL DES COÛTS (COST CALCULATION) ---
    fn calculate_cost(&self) -> f64 {
        let mut cost = 0.0;
        match self.get_movie().get_price_code() {
            REGULAR => {
                cost += 2.0;
                if self.get_days_rented() > 2 {
                    cost += f64::from(self.get_days_rented() - 2) * 1.5
                }
            }
            NEW_RELEASE => cost += f64::from(self.get_days_rented() * 3),
            CHILDRENS => {
                cost += 1.5;
                if self.get_days_rented() > 3 {
                    cost += f64::from(self.get_days_rented() - 3) * 1.5
                }
            }
            _ => {}
        }
        cost
    }
}

#[derive(Clone)]
pub struct Movie {
    _title: String,
    _price_code: i32,
}

impl Movie {
    pub(crate) fn get_title(&self) -> &str {
        self._title.as_str()
    }

    pub(crate) fn get_price_code(&self) -> i32 {
        self._price_code
    }

    pub(crate) fn new(name: String, price_code: i32) -> Movie {
        Movie { _title: name, _price_code: price_code }
    }
}

#[cfg(test)]
mod tests_customers {
    use crate::{CHILDRENS, Customer, Movie, NEW_RELEASE, REGULAR, Rental};

    #[test]
    fn test_customer() {
        let customer = Customer::new(String::from("Bob"))
            .add_rental(Rental::new(Movie::new(String::from("Jaws"), REGULAR), 2))
            .add_rental(Rental::new(Movie::new(String::from("Golden Eye"), REGULAR), 3))
            .add_rental(Rental::new(Movie::new(String::from("Short New"), NEW_RELEASE), 1))
            .add_rental(Rental::new(Movie::new(String::from("Long New"), NEW_RELEASE), 2))
            .add_rental(Rental::new(Movie::new(String::from("Bambi"), CHILDRENS), 3))
            .add_rental(Rental::new(Movie::new(String::from("Toy Story"), CHILDRENS), 4));
        let expected = concat!("",
        "Rental Record for Bob\n\n\n", // Trois sauts de ligne après l'en-tête
        "\tJaws\t2.00\n",
        "\tGolden Eye\t3.50\n",
        "\tShort New\t3.00\n",
        "\tLong New\t6.00\n",
        "\tBambi\t1.50\n",
        "\tToy Story\t3.00\n",
        "Amount owed is 19.00\nYou earned 7 frequent renter points\n"); // Pas de saut de ligne supplémentaire avant le pied de page
        assert_eq!(expected, customer.statement());
    }
}
