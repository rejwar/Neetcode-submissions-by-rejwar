impl Solution {
    pub fn are_sentences_similar(sentence1: String, sentence2: String) -> bool {
        let w1: Vec<&str> = sentence1.split(' ').collect();
        let w2: Vec<&str> = sentence2.split(' ').collect();

        let (shorter, longer) = if w1.len() <= w2.len() {
            (w1, w2)
        } else {
            (w2, w1)
        };

        let mut i = 0;
        while i < shorter.len() && shorter[i] == longer[i] {
            i += 1;
        }

        let mut j = 0;
        while j < shorter.len() - i
            && shorter[shorter.len() - 1 - j] == longer[longer.len() - 1 - j]
        {
            j += 1;
        }

        i + j == shorter.len()
    }
}