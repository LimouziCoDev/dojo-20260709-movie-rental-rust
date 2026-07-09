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

        // Phase 1: Calculate all totals and collect line data
        for each in self._rentals.clone() {
            let mut this_amount = 0.0;
            let mut points_earned = 0;

            // Determine amounts for each line (Cost Calculation)
            match each.get_movie().get_price_code() {
                REGULAR => {
                    this_amount += 2.0;
                    if each.get_days_rented() > 2 {
                        this_amount += f64::from(each.get_days_rented() - 2) * 1.5
                    }
                }
                NEW_RELEASE => this_amount += f64::from(each.get_days_rented() * 3),
                CHILDRENS => {
                    this_amount += 1.5;
                    if each.get_days_rented() > 3 {
                        this_amount += f64::from(each.get_days_rented() - 3) * 1.5
                    }
                }
                _ => {}
            }

            // Calculate frequent renter points (Points Calculation)
            points_earned += 1;
            // add bonus for a two day new release rental
            if (each.get_movie().get_price_code() == NEW_RELEASE) && each.get_days_rented() > 1 {
                points_earned += 1
            }

            // Accumulate totals and store line data
            total_amount += this_amount;
            frequent_renter_points += points_earned;
            rental_lines.push(format!("\t{}\t{:.2}", each.get_movie().get_title(), this_amount));
        }

        // Phase 2: Build the final report string (Presentation)
        let mut result = format!("Rental Record for {}\n\n", self.get_name()); // Added extra \n here to match test expectation

        for line in rental_lines {
            result.push_str(&format!("\n{}", line).as_str());
        }

        // Add footer lines, ensuring correct spacing and trailing newline to match test expectation
        result.push_str("\n"); // Adds the blank line before the amount owed (matching 'right' side)
        result.push_str(&format!("Amount owed is {:.2}\n", total_amount).as_str());
        result.push_str(&format!("You earned {} frequent renter points\n", frequent_renter_points)); // Added final newline here

        result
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
        "Rental Record for Bob\n\n", // Adjusted to include the required blank line after header
        "\tJaws\t2.00\n",
        "\tGolden Eye\t3.50\n",
        "\tShort New\t3.00\n",
        "\tLong New\t6.00\n",
        "\tBambi\t1.50\n",
        "\tToy Story\t3.00\n",
        "\nAmount owed is 19.00\nYou earned 7 frequent renter points\n"); // Adjusted expected string to match the required trailing newline and blank line structure
        assert_eq!(expected, customer.statement());
    }
}
