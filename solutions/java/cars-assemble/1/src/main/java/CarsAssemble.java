public class CarsAssemble {

    public double productionRatePerHour(int speed) {
        double x=(double) speed*221;
        if (speed>=1 && speed<=4) {
            return x*1.0;
        }else if (speed>=5 && speed<=8) {
            return x*0.9;
        }
        else if (speed==9) {
            return x*0.8;
        }else{
            return x*0.77;
        }
    }

    public int workingItemsPerMinute(int speed) {
        int x=(int)productionRatePerHour(speed)/60;
        return x;
    }
}
