use crate::wide::{mont_prod_128, nqr_128, mont_sub_128,mont_fma_128,mont_add_128};
/*

  Paul Underwood's quadratic Frobenius test. The general algorithm is for faster computation we branch according to residue class
  
  if N is a Residue 3 mod 4
   then must be a 5-PSP and Lucas(4,5)
  If N is a residue 5,11 mod 12
  then must be a 7-PRP and lucas(5,7)
  If N is a residue 1,7 mod 12 
   then must be a (a+2)-prp and Lucas(a+2,a+2)

 Consequently it appears to be substantially strengthened by the addition of a 2-Strong fermat test  
  
  
  
  Previously this test used Sergei Khashin's test, which while subject to a larger pseudoprime search,was slower and for jacobi(2,n)=-1 
  was subject to Frobenius test that required it to pass the witness-2 fermat test
*/


const fn underwood_param(n: u128) -> u128{

    let rem = n % 5;

    if rem == 3 || rem == 2 {
        return 3;
    }

    let rem = n % 12;

    if rem == 5 || rem == 7{
        return 4;
    }

    let rem = n % 21;

    if rem == 2 || rem == 8 || rem == 11 || rem == 10 || rem == 13 || rem == 19 {
        return 5;
    }
    
 
    let mut p = 6u128;

    loop {
 
        if nqr_128(p*p-4, n) {
            break;
        }
        p +=1;
    }
    p
}

// Underwood Zero n must be of the form 3 mod 4  
pub const fn underwood_zero(n: u128, one: u128,two: u128, inv: u128) -> bool{
   let nplus = n+1; 
   let mut s = one;
   let mut t = two;
   
   // Montgomery form of 5
   let res = mont_add_128(mont_add_128(two,two,n),one,n);//mont_add(mont_add(two,two,n),one,n);
   
   let mut temp : u128;
   let b = 128-nplus.leading_zeros();
   let mut idx = 3;
   
   // The first step taken out of the loop, we can entirely avoid two multiplications
   // First loop is s = 4, t= 3
   // if first bit is set then t = 2 , s = 11
   // This function can be sped up by using a precomputed lookup table of s, and t    
   if nplus>>(b-2)&1==1{
     s = mont_add_128(mont_add_128(res,res,n),one,n);//mont_add(mont_add(res,res,n),one,n);
   } else {
     s = mont_add_128(two,two,n);//mont_add(two,two,n);
     t = mont_add_128(t,one,n);
  }

   while idx < (b+1){     
     let tmp = mont_add_128(t,t,n);
     temp = mont_prod_128(s,tmp,inv,n);
     t=mont_prod_128(mont_sub_128(t,s,n),mont_add_128(t,s,n),inv,n);
     s = temp; 
     if (nplus>>(b-idx))&1==1{
         temp = mont_add_128(mont_add_128(s,s,n),t,n); 
         t = mont_sub_128(mont_add_128(t,t,n),s,n);
        s = temp;
     }
    idx+=1;
   }
   if s == 0 && t == res{
      return true;
   }
   return false;
}

pub const fn underwood_one(n: u128, one: u128,two: u128, inv: u128) -> bool{
   let nplus = n+1;
   let mut s = one;
   let mut t = two;
   let mut temp : u128;
   let four = mont_add_128(two,two,n);
   let ap = mont_add_128(one,two,n);
   let res = mont_add_128(ap,four,n);
   let mut idx = 2;
   let b : u32 = 128-nplus.leading_zeros();

   while idx < (b+1){ 
     let tmp = mont_add_128(s,mont_add_128(t,t,n),n); 
     temp = mont_prod_128(s,tmp,inv,n);
     t=mont_prod_128(mont_sub_128(t,s,n),mont_add_128(t,s,n),inv,n);
     s = temp;
     if (nplus>>(b-idx))&1==1{
         temp = mont_add_128(mont_add_128(mont_add_128(s,s,n),s,n),t,n);
         t = mont_sub_128(mont_add_128(t,t,n),s,n);
        s = temp;
     }
    idx+=1;
   }
   if s == 0 && t == res{
      return true;
   }
   return false;    
}

pub const fn underwood_general(n: u128, transform: u128,one: u128,two: u128, inv: u128) -> bool{

   let nplus = n+1;
   let mut s = one;
   let mut t = one;
   let mut temp : u128;
   let g = underwood_param(n);
   
   let a = mont_prod_128(g,transform,inv,n);
   let ap = mont_add_128(a,one,n);
   let res = mont_add_128(a,two,n);
   let mut idx = 2;
   let b : u32 = 128-nplus.leading_zeros();
   
   while idx < (b+1){
     let tmp = mont_fma_128(a,s,mont_add_128(t,t,n),inv,n);
     temp = mont_prod_128(s,tmp,inv,n);
     t=mont_prod_128(mont_sub_128(t,s,n),mont_add_128(t,s,n),inv,n);
     s = temp;
     if (nplus>>(b-idx))&1==1{
         temp = mont_fma_128(ap,s,t,inv,n);
         t = mont_sub_128(t,s,n);
        s = temp;
     }
    idx+=1;
   }
   if s == 0 && t == res{
      return true;
   }
   return false;
   }

/// Underwood's Quadratic Frobenius test, 128-bit only
// Handle the special cases a=0, and 1 which can be calculated substantially faster than the general case
pub const fn qft(n: u128, transform: u128,one: u128,two: u128, inv: u128) -> bool{
   if n&3==3{
      return underwood_zero(n,one,two,inv);
   }
   if n%6==5{
     return underwood_one(n,one,two,inv);
   } 
   else {
     return underwood_general(n,transform,one,two,inv);
   }
 }

