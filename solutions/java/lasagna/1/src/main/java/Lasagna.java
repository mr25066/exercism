public class Lasagna {
    public int expectedMinutesInOven(){
    return 40;
   }

   public int remainingMinutesInOven(int a){

    int tiempo=expectedMinutesInOven()-a;

    return tiempo;

   }
   
   public int preparationTimeInMinutes(int b){
    return b*2;
   }

   public int totalTimeInMinutes(int a ,int b){

       
    return a*2+b;
   }

    // TODO: define the 'expectedMinutesInOven()' method

    // TODO: define the 'remainingMinutesInOven()' method

    // TODO: define the 'preparationTimeInMinutes()' method

    // TODO: define the 'totalTimeInMinutes()' method
}
