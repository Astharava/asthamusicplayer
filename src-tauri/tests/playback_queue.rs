use asthamusicplayer_lib::playback::queue::{Queue, QueueItem, RepeatMode};

fn items(names: &[&str]) -> Vec<QueueItem> {
    names
        .iter()
        .map(|n| QueueItem {
            path: format!("/music/{n}.mp3"),
            title: (*n).to_string(),
            ..QueueItem::default()
        })
        .collect()
}

fn queue(names: &[&str], start: usize) -> Queue {
    let mut q = Queue::default();
    q.replace(items(names), start);
    q
}

fn current(q: &Queue) -> &str {
    q.current().map_or("-", |e| e.item.title.as_str())
}

fn titles(q: &Queue) -> Vec<&str> {
    q.entries().iter().map(|e| e.item.title.as_str()).collect()
}

/// Titles heard by letting the queue run to its end.
fn play_out(q: &mut Queue) -> Vec<String> {
    let mut heard = vec![current(q).to_string()];
    while q.advance(true) {
        heard.push(current(q).to_string());
        assert!(heard.len() < 50);
    }
    heard
}

#[test]
fn plays_in_order_from_the_chosen_track_and_then_ends() {
    let mut q = queue(&["a", "b", "c"], 1);
    assert_eq!(play_out(&mut q), ["b", "c"]);
    assert_eq!(current(&q), "c");
}

#[test]
fn repeat_all_wraps_in_both_directions() {
    let mut q = queue(&["a", "b"], 1);
    q.set_repeat(RepeatMode::All);
    assert!(q.advance(true));
    assert_eq!(current(&q), "a");
    assert!(q.back());
    assert_eq!(current(&q), "b");
}

#[test]
fn repeat_one_replays_automatically_but_next_still_moves() {
    let mut q = queue(&["a", "b"], 0);
    q.set_repeat(RepeatMode::One);
    assert!(q.advance(true));
    assert_eq!(current(&q), "a");
    assert!(q.advance(false));
    assert_eq!(current(&q), "b");
}

#[test]
fn going_back_from_the_first_track_stays_there() {
    let mut q = queue(&["a", "b"], 0);
    assert!(q.back());
    assert_eq!(current(&q), "a");
}

#[test]
fn shuffle_plays_every_track_once_without_reordering_the_list() {
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let mut q = queue(&names, 2);
    q.set_shuffle(true);
    assert_eq!(current(&q), "c");
    assert_eq!(titles(&q), names);
    let mut heard = play_out(&mut q);
    assert_eq!(heard[0], "c");
    heard.sort();
    assert_eq!(heard, names);
}

#[test]
fn shuffle_actually_changes_the_order() {
    let names: Vec<String> = (0..30).map(|i| i.to_string()).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut q = queue(&refs, 0);
    q.set_shuffle(true);
    assert_ne!(play_out(&mut q), names);
}

#[test]
fn turning_shuffle_off_continues_from_the_current_track_in_list_order() {
    let mut q = queue(&["a", "b", "c"], 0);
    q.set_shuffle(true);
    let second = q.entries()[1].id;
    q.jump(second);
    q.set_shuffle(false);
    assert_eq!(play_out(&mut q), ["b", "c"]);
}

#[test]
fn play_next_goes_right_after_the_current_track_even_when_shuffled() {
    for shuffle in [false, true] {
        let mut q = queue(&["a", "b", "c"], 0);
        q.set_shuffle(shuffle);
        q.play_next(items(&["x", "y"]));
        assert_eq!(titles(&q), ["a", "x", "y", "b", "c"]);
        assert!(q.advance(true));
        assert_eq!(current(&q), "x");
        assert!(q.advance(true));
        assert_eq!(current(&q), "y");
    }
}

#[test]
fn appended_tracks_are_played_too() {
    let mut q = queue(&["a"], 0);
    q.append(items(&["b"]));
    assert_eq!(play_out(&mut q), ["a", "b"]);
}

#[test]
fn removing_the_current_track_selects_the_one_after_it() {
    let mut q = queue(&["a", "b", "c"], 1);
    let b = q.current().unwrap().id;
    assert!(q.remove(b), "current changed");
    assert_eq!(current(&q), "c");
    let a = q.entries()[0].id;
    assert!(!q.remove(a));
    let c = q.current().unwrap().id;
    assert!(q.remove(c));
    assert_eq!(current(&q), "-");
}

#[test]
fn moving_an_entry_changes_the_order_of_play() {
    let mut q = queue(&["a", "b", "c"], 0);
    q.move_entry(2, 1);
    assert_eq!(titles(&q), ["a", "c", "b"]);
    assert_eq!(play_out(&mut q), ["a", "c", "b"]);
    q.move_entry(9, 0);
    assert_eq!(titles(&q).len(), 3);
}

#[test]
fn the_same_file_can_be_queued_twice() {
    let q = queue(&["a", "a"], 0);
    assert_ne!(q.entries()[0].id, q.entries()[1].id);
}

#[test]
fn every_change_to_the_list_bumps_the_version() {
    let mut q = queue(&["a"], 0);
    let v = q.version();
    q.append(items(&["b"]));
    assert!(q.version() > v);
    let v = q.version();
    q.clear();
    assert!(q.version() > v);
    assert!(q.current().is_none());
}
