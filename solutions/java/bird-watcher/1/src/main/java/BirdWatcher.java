
class BirdWatcher {
    private final int[] birdsPerDay;

    public BirdWatcher(int[] birdsPerDay) {
        this.birdsPerDay = birdsPerDay.clone();
    }

    public static int[] getLastWeek() {
        int[] b = { 0, 2, 5, 3, 7, 8, 4 };
        return b;

    }

    public int getToday() {
        return birdsPerDay[6];

    }

    public void incrementTodaysCount() {
        birdsPerDay[6]++;
    }

    public boolean hasDayWithoutBirds() {
        for (int b : birdsPerDay) {
            if (b == 0) {
                return true;
            }
        }
        return false;
    }

    public int getCountForFirstDays(int numberOfDays) {
        int b = 0;
        if (numberOfDays > 7) {
            numberOfDays = 7;
        }
        for (int i = 0; i < numberOfDays; i++) {
            b = b + birdsPerDay[i];
        }
        return b;
    }

    public int getBusyDays() {
        int a = 0;

        for (int i : birdsPerDay) {
            if (i >= 5) {
                a++;
            }
        }
        return a;

    }
}
