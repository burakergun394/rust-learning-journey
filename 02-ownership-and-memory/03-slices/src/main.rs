fn main() {
    let mut response_times: [u32; 6] = [
        120, 250, 80, 450, 300, 150
    ];

    let average = calculate_average(&response_times[0..3]);
    println!("Average Response Time: {average}");

    let max_time = find_max(&response_times[3..6]);
    println!("Max Response Time: {max_time}");

    reset_times(&mut response_times[0..2]);
    println!("Response Times {:?}", &response_times);
}

fn calculate_average(times: &[u32]) -> f64 {
    if times.is_empty() {
        return 0.0;
    }

    let sum: u64 = times.iter().map(|&time| u64::from(time)).sum();
    sum as f64 / times.len() as f64
}
fn find_max(times: &[u32]) -> u32 {
    *times.iter().max().unwrap_or(&0)
}

fn reset_times(times: &mut [u32]) {
    for time in times {
        *time = 0;
    }
}