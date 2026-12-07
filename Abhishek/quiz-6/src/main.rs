use futures::{stream,StreamExt};
#[tokio::main(flavor="current_thread")]
async fn main(){
    let mut values=stream::iter([2,4,6]);
    while let Some(value)=values.next().await {println!("{value}");}
    let completed=tokio::time::timeout(std::time::Duration::from_millis(1),
        tokio::time::sleep(std::time::Duration::from_millis(100))).await;
    println!("{}",completed.is_ok());
}



















// \l	List all databases (add + for sizes and descriptions: \l+)
// \c dbname	Connect (switch) to a different database
// \dn	List schemas in the current database
// \dt	List tables in the current schema (use \dt *.* for all schemas)
// \d tablename	Describe a table's columns, data types, indexes, and constraints
// \dv	List views
// \df	List functions
// \du	List roles/users and their permissions
// \q	Quit psql
