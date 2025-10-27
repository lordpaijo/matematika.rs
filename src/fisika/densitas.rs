//  untuk mencari nilai densitas
fn densitas(m:f64, v:f64)-> f64{
  m/v
}

#[test]
fn test_densitas(){
  assert_eq!(densitas(12.0, 6.0), 2.0);
}
