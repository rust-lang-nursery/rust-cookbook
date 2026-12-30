use rust_decimal::Decimal;

fn is_balanced(income: Decimal, expenses: &[Decimal]) -> bool {
    expenses.iter().sum::<Decimal>() == income
}

fn main() {
    let income = Decimal::new(3000, 2);
    let expenses = [Decimal::new(1245, 2), Decimal::new(1755, 2)];
    println!("Budget balanced: {}", is_balanced(income, &expenses));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_and_twenty_cents_balance_thirty_cents() {
        let expenses = [Decimal::new(10, 2), Decimal::new(20, 2)];
        assert!(is_balanced(Decimal::new(30, 2), &expenses));
    }

    #[test]
    fn one_cent_difference_is_unbalanced() {
        let expenses = [Decimal::new(10, 2), Decimal::new(20, 2)];
        assert!(!is_balanced(Decimal::new(29, 2), &expenses));
        assert!(!is_balanced(Decimal::new(31, 2), &expenses));
    }
}
