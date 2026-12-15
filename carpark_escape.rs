use itertools::Itertools;

fn escape(a: &[Vec<i32>]) -> Vec<String> {
    let mut y = a.iter().position(|t| t.contains(&2)).unwrap();
    let mut x = a[y].iter().position(|e| e==&2).unwrap();
    let mut v = vec![];
    while (y,x)!=(a.len()-1,a[0].len()-1) {
        if a[y][x]==1 {
            v.push('D');
            y += 1;
        }
        else if a[y].contains(&1) {
            let k = a[y].iter().position(|e| e==&1).unwrap();
            v.push(if x<k {'R'} else {'L'});
            x = if x<k {x+1} else {x-1};
        }
        else {
            v.push('R');
            x += 1;
        }
    }
    let mut r = vec![];
    for (k,v) in &v.into_iter().group_by(|k| *k) {
        r.push(format!("{k}{}",v.count()))
    }
    r
}