use tokio::time::{sleep, timeout, Duration};
use std::time::Instant;
async fn make_coffee() {
    println!("Making Coffee....");
    // sleep(Duration::from_secs(2)).await;
    
    // for i in 1..5{
    //     std::thread::sleep(Duration::from_secs(i));
    // }
    tokio::join!(
        sleep(Duration::from_secs(2)),
        sleep(Duration::from_secs(2)),
        sleep(Duration::from_secs(2)),
        sleep(Duration::from_secs(2))
    );
    println!("Coffee is ready....");
}
async fn make_tea(){
    println!("Making Tea....");
    sleep(Duration::from_secs(1)).await;
    println!("Tea is ready...")
}




#[tokio::main]
async fn main() {

    let result =  timeout(
        Duration::from_secs(5),
        sleep(Duration::from_secs(3))
    ).await;

    match result {
        Ok(_) => println!("Completed"),
        Err(_) => println!("Timeout"),
    }

    let start = Instant::now();
    println!("Starting...");
    let coffee = tokio::spawn(make_coffee());
    let tea = tokio::spawn(make_tea());

    coffee.await.unwrap();
    tea.await.unwrap();

    println!("Finished!");
    let handle = tokio::spawn(async{
        println!("Running in a Tokio task");
        42
    });

    let result = handle.await.unwrap();

    let elapsed = start.elapsed();

    
    println!("Result: {result}");
    
    println!("Executed in {:.2} seconds", elapsed.as_secs_f64());
}
