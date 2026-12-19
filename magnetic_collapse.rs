fn collapse_magnets(arr: &[i64]) -> Vec<i64> {
    let mut a = arr.iter().cloned().rev().collect::<Vec<i64>>();
    let mut r: Vec<i64> = vec![];
    while a.len()>0 {
        let x = a.pop().unwrap();
        if r.len()==0 || x.signum()==r[r.len()-1].signum() {
            r.push(x);
            continue
        }
        let y = r.pop().unwrap();
        if x.abs()!=y.abs() {
            a.push((if x.abs()>y.abs() {x.signum()} else {y.signum()})*(y.abs()-x.abs()).abs())
        }
        else {
            a.push(x.signum()*(y.abs()+x.abs()))
        }
    }
    r
}