mod models;

use models::{AccountStatus, Farmer, Container, announce_factory_item};

use std::collections::HashMap;

fn main(){

    let mut factory_register : HashMap<u32, Farmer> = HashMap::new();

    factory_register.insert(103, Farmer::new(String::from("John Maina")));
    factory_register.insert(104, Farmer::new(String::from("Jane Ndungu")));

    if let Some(farmer) = factory_register.get_mut(&101){
        farmer.balance = 7890.90;
        farmer.tea_weight = 67890.98;
        farmer.debt_loan =  7890.98;
        farmer.fertilizer_loan = 34848.90;

        farmer.monthly_payment();
    }

    let box1 = Container{
        label : String::from("Processed Tea"),
        content : 500,
    };

    let box2 = Container{
        label : String::from("Fertilizer"),
        content : "Tea Leaves"
    };

    box2.read_label();
    announce_factory_item("We aill be closed On Jamhuri Day!");
    announce_factory_item(7867);
    
}