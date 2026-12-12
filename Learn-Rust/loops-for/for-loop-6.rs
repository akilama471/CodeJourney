/* Rust වල loop, while, for වගේ loops භාවිතා කරනකොට සමහර අවස්ථාවල
 * inner loop එක ඇතුළේ සිට outer loop එකත් stop කරන්න අවශ්‍ය වෙනවා.
 *
 * Inner loop එක ඇතුළේ සිට Outer loop එකත් stop කරන්න අවශ්‍ය නම් Rust වල Loop Label භාවිතා කරන්න පුළුවන්.
 */
fn main() {
    'outer: for i in 1..=3 {
        for j in 1..=3 {
            if j == 2 {
                break 'outer;
            }
            println!("i = {}, j= {}", i, j);
        }
    }
}
