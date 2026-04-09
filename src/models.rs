pub enum AccountStatus{
    Active,
    Frozen(String),
    Closed,
}

pub struct Farmer{
   pub name : String,
   pub balance : f64,
   pub tea_weight: f64,
   pub debt_loan : f64,
   pub fertilizer_loan : f64,
   pub status : Option<AccountStatus>,
}

pub struct Container<T>{
   pub label : String,
   pub content: T,
}

impl Farmer{
    pub fn new(name:String) -> Self{
        Self{
            name,
            balance : 0.0,
            tea_weight : 0.0,
            debt_loan : 0.0,
            fertilizer_loan : 0.0,
            status : Some(AccountStatus::Active),
        }
    }

    pub fn monthly_payment(& mut self){
        if let Some(AccountStatus::Active) = self.status{
            let gross_payment = self.tea_weight * 10.0;
            let total_deductions = self.debt_loan + self.fertilizer_loan;

            let net_pay = gross_payment - total_deductions;

            self.balance += net_pay;

            println!("--Processing Payments: {} --", self.name);
            println!("Total deductions{} = Debt loan : {} , Fertilizer Debt : {}", total_deductions, self.debt_loan, self.fertilizer_loan);
            println!("Net pay : {}", net_pay);

            // Reset Monthly Stats.

            self.tea_weight = 0.0;
            self.debt_loan = 0.0;
            self.fertilizer_loan = 0.0;
        }else{
            println!("{} Account Not found", self.name)
        }
    }
}

impl<T> Container<T>{
    pub fn read_label(&self){
        println!("The content inside is {}", self.label)
    }
}

impl Container<u32>{
    pub fn double_content(& mut self){
        self.content *= 2;
        println!("We have {} in the contaner", self.content)
    }
}

pub fn announce_factory_item<T : std::fmt::Display>(item : T){
    println!("We have this announcement {}", item)
}
