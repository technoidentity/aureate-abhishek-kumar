struct TokenBucket {
    capacity: u32,
    tokens: u32,
}

impl TokenBucket {
    fn new(capacity: u32) -> Self {
        /*
            Token bucket with integer lazy fill with no decimals
            refill = time_elapsed * capacity/ window
            if token + refill >= capacity {
                return capacity
            }else{
                return token + refill
            }
            also if tokens > 0 {
                tokens -= used
            }else{
                tokens = 0
            }
        */
        // TODO: Create a bucket that starts full.
        Self {
            capacity,
            tokens: capacity,
        }
    }

    fn allow_request(&mut self) -> bool {
        // TODO:
        // If a token is available:
        //   consume one token
        //   return true
        //
        // Otherwise return false.
        if self.tokens > 0{
            self.tokens-=1;
            true

        }else{
            false
        }


    }

}

fn main() {
    let mut bucket = TokenBucket::new(3);

    for i in 1..=5 {
        println!(
            "Request {}: {}",
            i,
            bucket.allow_request()
        );
    }
}
#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn test_bucket_starts_full(){
        let bucket = TokenBucket::new(5);
        assert_eq!(bucket.tokens, 5);
    }

    #[test]
    fn test_request_consumes_token() {
        let mut bucket = TokenBucket::new(5);
        assert!(bucket.allow_request());
        assert_eq!(bucket.tokens,4);
    }
    #[test]
    fn test_empty_bucket_rejects_req(){
        let mut bucket = TokenBucket::new(1);
        assert!(bucket.allow_request());
        assert!(!bucket.allow_request());
        asser_eq!(bucket.tokens, 0);
    }
}
