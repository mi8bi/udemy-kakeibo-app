use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum IncomeCategory {
    Salary,
    Bonus,
    Other,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum ExpenseCategory {
    Food,
    Hobby,
    Other,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Category {
    Income(IncomeCategory),
    Expense(ExpenseCategory),
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub struct Item {
    name: String,
    category: Category,
    price: u32,
    date: NaiveDate,
}

impl Item {
    pub fn new(name: String, category: Category, price: u32, date: NaiveDate) -> Self {
        Self {
            name,
            category,
            price,
            date,
        }
    }

    pub fn get_category(register_type: u8, category_type: u8) -> Category {
        match register_type {
            0 => {
                let income_category = match category_type {
                    0 => IncomeCategory::Salary,
                    1 => IncomeCategory::Bonus,
                    _ => IncomeCategory::Other,
                };
                Category::Income(income_category)
            }
            _ => {
                let expense_category = match category_type {
                    0 => ExpenseCategory::Food,
                    1 => ExpenseCategory::Hobby,
                    _ => ExpenseCategory::Other,
                };
                Category::Expense(expense_category)
            }
        }
    }
}
