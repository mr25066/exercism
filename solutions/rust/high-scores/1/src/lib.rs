#[derive(Debug)]
pub struct HighScores{
    score:Vec<u32>
}

impl HighScores {
    pub fn new(scores: &[u32]) -> Self {
        let score =scores.to_vec() ;
        HighScores { score }
    

    }

    pub fn scores(&self) -> &[u32] {
        self.score.as_slice()
    }

    pub fn latest(&self) -> Option<u32> {
        match self.score.last()  {
            Some(valor)=>Some(*valor),
            None=>None
        }
    }

    pub fn personal_best(&self) -> Option<u32> {
        match self.score.iter().max()  {
            Some(valor)=>Some(*valor),
            None=>None
        }
    }

    pub fn personal_top_three(&self) -> Vec<u32> {
        let mut s=self.score.clone();
        s.sort();
       let s:Vec<_> = s.iter().rev().take(3).copied().collect();
       s
    }
}
