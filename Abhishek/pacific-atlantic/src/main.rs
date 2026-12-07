use std::io::{self, Read};
fn dfs_atlantic(
    i: usize,
    j: usize,
    n: usize,
    m: usize,
    grid: &Vec<Vec<i32>>,
    vis: &mut Vec<Vec<i32>>,
){
    vis[i][j] = 1;
    let drow = vec![-1,0,1,0];
    let dcol = vec![0,-1,0,1];
    for k in 0..4{
        let nrow = i as i32 + drow[k];
        let ncol = j as i32 + dcol[k];
        if
            nrow >= 0
            && ncol >= 0
            && nrow < n as i32
            && ncol < m as i32
            && vis[nrow as usize][ncol as usize] == 0
            && grid[nrow as usize][ncol as usize] >= grid[i][j]
        {
            dfs_atlantic(nrow as usize, ncol as usize, n, m, grid, vis);
        }
    }
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let m: usize = it.next().unwrap().parse().unwrap();
    if n == 0 || m == 0 {
        return;
    }

    let mut grid = vec![vec![0; m]; n];
    for i in 0..n {
        for j in 0..m {
            grid[i][j] = it.next().unwrap().parse().unwrap();
        }
    }

    let mut pacific = vec![vec![0; m]; n];
    let mut atlantic = vec![vec![0; m]; n];

    for i in 0..n {
        dfs_atlantic(i, 0, n, m, &grid, &mut pacific);
        dfs_atlantic(i, m - 1, n, m, &grid, &mut atlantic);
    }

    for j in 0..m {
        dfs_atlantic(0, j, n, m, &grid, &mut pacific);
        dfs_atlantic(n - 1, j, n, m, &grid, &mut atlantic);
    }

    for i in 0..n {
        for j in 0..m {
            if pacific[i][j] == 1 && atlantic[i][j] == 1 {
                println!("{} {}", i, j);
            }
        }
    }
}
