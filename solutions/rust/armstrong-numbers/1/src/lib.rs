pub fn is_armstrong_number(num: u32) -> bool {
let mut suma = 0 ;
let mut n =num ;
let mut di=0;
while n>0 {
    n/=10;
    
    di+=1;
}
let mut n =num ;

while n>0 {
    let m =n%10 ;
    suma=suma+(m.pow(di));
    println!("{m},{di}");
    n/=10;

}
if suma==num{
    true
}else {
    false
}
}
