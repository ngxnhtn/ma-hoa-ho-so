//! Chưa chắc: Lần nhắc có thể là của nhiều Thực thể. Duyệt bằng cách chọn nó là
//! của Thực thể nào (văn bản giả lập; tên đều là giả).

mod common;

use common::{EXACT, lines_doc};
use engine::EntityType::{self, *};
use engine::{Case, EntityId, MentionRef, Target};

fn case(lines: &[&str]) -> Case {
    Case::new(lines_doc(&[lines]))
}

/// Gắn chỗ đầu tiên khớp đúng `query` vào một Thực thể mới.
fn add_first(case: &mut Case, query: &str, entity_type: EntityType) -> EntityId {
    let first = case.search(query, EXACT).into_iter().next().expect("có trong văn bản").mention;
    case.add_mentions(Target::New { entity_type, value: query.into() }, vec![first]).unwrap()
}

/// Các Lần nhắc Chưa chắc, theo thứ tự danh sách.
fn uncertain(case: &Case) -> Vec<MentionRef> {
    case.entities()
        .into_iter()
        .flat_map(|e| {
            let id = e.id;
            let flagged = e.needs_review.into_iter().enumerate().filter(|(_, f)| *f);
            flagged.map(move |(index, _)| MentionRef { entity: id, index })
        })
        .collect()
}

/// (chữ, Chưa chắc) của các Lần nhắc của Thực thể `id`.
fn mentions(case: &Case, id: EntityId) -> Vec<(String, bool)> {
    let e = case.entities().into_iter().find(|e| e.id == id).expect("Thực thể còn đó");
    e.mentions.into_iter().map(|m| m.text).zip(e.needs_review).collect()
}

const TWO_HUNGS: &[&str] = &[
    "Bị cáo Nguyễn Văn Hùng gặp bị hại Trần Mạnh Hùng và chị Lê Thị Hoa.",
    "Hùng bỏ chạy.",
];

#[test]
fn a_given_name_shared_by_two_people_could_be_either_of_them() {
    let mut case = case(TWO_HUNGS);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_first(&mut case, "Trần Mạnh Hùng", Person);
    add_first(&mut case, "Lê Thị Hoa", Person);
    case.propagate();

    let flagged = uncertain(&case);

    assert_eq!(flagged.len(), 1, "chữ Hùng đứng riêng Chưa chắc");
    assert_eq!(case.possible_owners(flagged[0]).unwrap(), [nguyen, tran]);
}

#[test]
fn a_misread_full_name_could_be_any_person_it_matches_without_diacritics() {
    let mut case = case(&[
        "Bị cáo Nguyễn Văn Hùng, bị cáo Nguyễn Văn Hưng và bị hại Trần Mạnh Hùng.",
        "Nguyễn Văn Hung im lặng.",
    ]);
    let hung = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let hưng = add_first(&mut case, "Nguyễn Văn Hưng", Person);
    add_first(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();

    let flagged = uncertain(&case);

    assert_eq!(flagged.len(), 1, "Nguyễn Văn Hung Chưa chắc");
    assert_eq!(case.possible_owners(flagged[0]).unwrap(), [hung, hưng]);
}

#[test]
fn a_certain_mention_has_no_choices() {
    let mut case = case(TWO_HUNGS);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);

    assert_eq!(case.possible_owners(MentionRef { entity: nguyen, index: 0 }).unwrap(), []);
}

#[test]
fn moving_an_uncertain_mention_to_another_person_settles_it_for_good() {
    let mut case = case(TWO_HUNGS);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let tran = add_first(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();
    let flagged = uncertain(&case)[0];
    let other = if flagged.entity == nguyen { tran } else { nguyen };

    case.move_mention(flagged, other).unwrap();
    case.propagate();

    let now = mentions(&case, other);
    assert_eq!(now.last().unwrap(), &("Hùng".to_string(), false));
    assert!(uncertain(&case).is_empty(), "người dùng đã chọn: không còn Chưa chắc");
    let moved = MentionRef { entity: other, index: now.len() - 1 };
    let regions = case.redaction_plan(&[]).regions;
    let region = regions.into_iter().find(|r| r.mention == Some(moved)).expect("chỗ đó vẫn bị che");
    let owner_label = case.entities().into_iter().find(|e| e.id == other).unwrap().label;
    assert_eq!(region.label, owner_label, "chỗ đó mang Tên nhãn của người được chọn");
}

#[test]
fn choosing_the_person_it_was_given_to_just_settles_it() {
    let mut case = case(TWO_HUNGS);
    add_first(&mut case, "Nguyễn Văn Hùng", Person);
    add_first(&mut case, "Trần Mạnh Hùng", Person);
    case.propagate();
    let flagged = uncertain(&case)[0];
    let before = mentions(&case, flagged.entity).len();

    case.move_mention(flagged, flagged.entity).unwrap();

    assert!(uncertain(&case).is_empty());
    assert_eq!(mentions(&case, flagged.entity).len(), before);
}

#[test]
fn moving_the_only_mention_away_drops_the_empty_entity() {
    let mut case = case(TWO_HUNGS);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let hoa = add_first(&mut case, "Lê Thị Hoa", Person);

    case.move_mention(MentionRef { entity: hoa, index: 0 }, nguyen).unwrap();

    assert!(case.entities().iter().all(|e| e.id != hoa));
    assert_eq!(mentions(&case, nguyen).len(), 2);
}

#[test]
fn moving_to_an_unknown_entity_or_from_a_bad_index_changes_nothing() {
    let mut case = case(TWO_HUNGS);
    let nguyen = add_first(&mut case, "Nguyễn Văn Hùng", Person);
    let before = case.clone();

    assert!(case.move_mention(MentionRef { entity: nguyen, index: 0 }, EntityId(999)).is_err());
    assert!(case.move_mention(MentionRef { entity: nguyen, index: 5 }, nguyen).is_err());
    assert_eq!(case, before);
}
