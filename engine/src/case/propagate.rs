//! Che đồng loạt: từ các Thực thể đã biết, tìm mọi Lần nhắc khác của chúng trong
//! Tài liệu, chịu lỗi OCR.

use super::{Case, Entity, EntityId, MentionRef, Origin, Position};
use crate::suggest::lone_capitalized_words;
use crate::{EntityType, Error, Mention, Result, SearchOptions};

/// Một Lần nhắc Che đồng loạt tìm được, chưa gắn vào Thực thể.
struct Claim {
    entity: EntityId,
    mention: Mention,
    /// Không chắc Lần nhắc thuộc Thực thể này: gắn cờ Chưa chắc.
    needs_review: bool,
}

impl Case {
    /// Sau khi người dùng tạo Thực thể mới: Che đồng loạt, trừ khi đang đánh
    /// dấu Dữ liệu chuẩn.
    pub fn propagate_after_new_entity(&mut self) {
        if !self.marking_ground_truth {
            self.propagate();
        }
    }

    /// Tìm mọi Lần nhắc khác của các Thực thể đã có và gắn vào chúng. Chỗ đã
    /// thuộc một Thực thể thì bỏ qua.
    pub fn propagate(&mut self) {
        let claims = self.full_value_claims();
        self.apply_claims(claims);
        let claims = self.absorb_lone_given_names();
        self.apply_claims(claims);
        let claims = self.given_name_claims();
        self.apply_claims(claims);
        self.flag_shared_given_names();
    }

    /// Các Thực thể mà Lần nhắc Chưa chắc `at` có thể thuộc về, theo thứ tự xuất
    /// hiện, kể cả Thực thể đang tạm giữ nó: cùng Nhãn che, và mang Tên gọi đó
    /// (Lần nhắc là một chữ) hay khớp nguyên giá trị khi bỏ dấu, chịu lỗi OCR.
    /// Lần nhắc chắc chắn thì không có lựa chọn nào.
    pub fn possible_owners(&self, at: MentionRef) -> Result<Vec<EntityId>> {
        let owner = &self.entities[self.index_of(at.entity)?];
        let m = owner.mentions.get(at.index).ok_or(Error::InvalidMention)?;
        if !self.needs_review.contains(&self.position(m)) {
            return Ok(Vec::new());
        }
        let word = m.text.trim().to_lowercase();
        let lone = !word.contains(char::is_whitespace);
        let given_name_owners = if lone && owner.entity_type == EntityType::Person {
            let people = self.people_by_given_name();
            let sharing = people.iter().filter(|(_, g)| *g == word).map(|(id, _)| *id).collect();
            self.named_in_same_document(sharing, self.position(m))
        } else {
            Vec::new()
        };
        let mut owners: Vec<&Entity> = self
            .entities
            .iter()
            .filter(|e| e.entity_type == owner.entity_type)
            .filter(|e| {
                e.id == owner.id
                    || given_name_owners.contains(&e.id)
                    || self.value_hits(e).iter().any(|h| h.spans == m.spans)
            })
            .collect();
        owners.sort_by_key(|e| self.first_appearance(e));
        Ok(owners.into_iter().map(|e| e.id).collect())
    }

    /// Tên gọi đứng riêng của Người mà nay nhiều người cùng mang (ví dụ người
    /// dùng vừa tạo thêm một "… Hùng"): Chưa chắc, trừ chỗ người dùng đã quyết định.
    fn flag_shared_given_names(&mut self) {
        let people = self.people_by_given_name();
        let shared = |word: &str, at: Position| {
            let owners = people.iter().filter(|(_, g)| g == word).map(|(id, _)| *id).collect();
            self.named_in_same_document(owners, at).len() > 1
        };
        let mut flagged = Vec::new();
        for e in self.entities.iter().filter(|e| e.entity_type == EntityType::Person) {
            for m in &e.mentions {
                let word = m.text.trim().to_lowercase();
                let at = self.position(m);
                if !word.contains(char::is_whitespace) && shared(&word, at) && !self.confirmed.contains(&at) {
                    flagged.push(at);
                }
            }
        }
        self.needs_review.extend(flagged);
    }

    /// Mọi Người, kèm tên gọi (chữ cuối, viết thường).
    fn people_by_given_name(&self) -> Vec<(EntityId, String)> {
        self.entities
            .iter()
            .filter(|e| e.entity_type == EntityType::Person)
            .filter_map(|e| Some((e.id, e.value.split_whitespace().last()?.to_lowercase())))
            .collect()
    }

    /// Người mang họ tên đầy đủ (từ hai chữ), và người chỉ biết tên gọi do người
    /// dùng tạo (có thể là người khác): những người một Đề xuất tên gọi có thể là.
    fn full_name_holders(&self) -> Vec<(EntityId, String)> {
        let holder = |id: &EntityId| {
            self.entities.iter().any(|e| e.id == *id && (e.value.split_whitespace().count() >= 2 || e.origin == Origin::User))
        };
        self.people_by_given_name().into_iter().filter(|(id, _)| holder(id)).collect()
    }

    /// Đề xuất Người chỉ có tên gọi ("anh Hùng") mà Hồ sơ có người mang họ tên
    /// đầy đủ với tên gọi đó: bỏ Thực thể đó, các Lần nhắc của nó được gán như
    /// tên gọi đứng riêng.
    fn absorb_lone_given_names(&mut self) -> Vec<Claim> {
        let people = self.full_name_holders();
        // Thực thể người dùng đã đụng tới (Giữ lại, Nhãn tuỳ chỉnh) thì để nguyên.
        let lone = |e: &Entity| {
            e.entity_type == EntityType::Person
                && e.origin == Origin::Suggestion
                && !e.kept
                && e.custom_label.is_none()
                && e.value.split_whitespace().count() == 1
                && people.iter().any(|(id, g)| *id != e.id && *g == e.value.to_lowercase())
        };
        let (absorbed, kept): (Vec<Entity>, Vec<Entity>) = std::mem::take(&mut self.entities).into_iter().partition(lone);
        self.entities = kept;
        absorbed
            .into_iter()
            .flat_map(|e| {
                let given = e.value.to_lowercase();
                e.mentions.into_iter().map(move |m| (given.clone(), m))
            })
            .map(|(given, mention)| self.given_name_claim(&people, &given, mention))
            .collect()
    }

    /// Chỗ khớp nguyên giá trị của từng Thực thể (bỏ qua dấu, chịu lỗi OCR).
    /// Một chỗ khớp nhiều Thực thể: thuộc Thực thể có giá trị đúng từng chữ; không
    /// có thì thuộc Thực thể được nhắc gần nhất, kèm cờ Chưa chắc ("Nguyễn Văn
    /// Hung" giữa "… Hùng" và "… Hưng").
    fn full_value_claims(&self) -> Vec<Claim> {
        // Mỗi chỗ khớp: các Thực thể khớp, và Thực thể khớp đúng chữ (nếu có).
        let mut places: Vec<(Mention, Vec<EntityId>, Option<EntityId>)> = Vec::new();
        for e in &self.entities {
            for mention in self.value_hits(e) {
                let exact = same_words(&mention.text, &e.value);
                match places.iter_mut().find(|(m, _, _)| m.spans == mention.spans) {
                    Some((_, owners, exact_owner)) => {
                        owners.push(e.id);
                        if exact && exact_owner.is_none() {
                            *exact_owner = Some(e.id);
                        }
                    }
                    None => places.push((mention, vec![e.id], exact.then_some(e.id))),
                }
            }
        }
        places
            .into_iter()
            .map(|(mention, owners, exact_owner)| {
                let at = self.position(&mention);
                match (exact_owner, owners.as_slice()) {
                    (Some(entity), _) | (None, &[entity]) => Claim { entity, mention, needs_review: false },
                    _ => Claim { entity: self.nearest(&owners, at), mention, needs_review: true },
                }
            })
            .collect()
    }

    /// Các chỗ khớp nguyên giá trị của Thực thể `e` (bỏ qua dấu, chịu lỗi OCR);
    /// Thực thể không Che đồng loạt theo giá trị thì không có.
    fn value_hits(&self, e: &Entity) -> Vec<Mention> {
        if !propagates_by_value(e) {
            return Vec::new();
        }
        // Số (điện thoại, giấy tờ…) phải khớp đúng: sai một chữ số là số khác.
        let numeric = e.value.chars().any(|c| c.is_ascii_digit());
        let opts = SearchOptions { ignore_diacritics: true, ocr_tolerant: !numeric };
        let hits = self.find_text(&e.value, opts).into_iter();
        // Viết hoa như giá trị: "xã hội" không phải "Xã Hội", "nguyễn văn an" không phải tên.
        hits.filter(|m| capitals(&m.text) == capitals(&e.value)).collect()
    }

    /// Tên gọi (chữ cuối của họ tên) đứng riêng. Một người mang tên đó: gán cho
    /// người đó. Nhiều người: gán cho người được nhắc gần nhất phía trước (hoặc
    /// gần nhất phía sau, nếu chưa ai được nhắc trước), kèm cờ Chưa chắc.
    fn given_name_claims(&self) -> Vec<Claim> {
        let people = self.people_by_given_name();
        lone_capitalized_words(&self.text)
            .into_iter()
            .filter_map(|mention| {
                let given = mention.text.to_lowercase();
                people.iter().any(|(_, g)| *g == given).then(|| self.given_name_claim(&people, &given, mention))
            })
            .collect()
    }

    /// Gán Lần nhắc Tên gọi `given` cho người mang Tên gọi đó (có ít nhất một
    /// người), ưu tiên người có họ tên trong cùng Tài liệu.
    fn given_name_claim(&self, people: &[(EntityId, String)], given: &str, mention: Mention) -> Claim {
        let at = self.position(&mention);
        let sharing = people.iter().filter(|(_, g)| g == given).map(|(id, _)| *id).collect();
        let owners = self.named_in_same_document(sharing, at);
        match owners[..] {
            [entity] => Claim { entity, mention, needs_review: false },
            _ => Claim { entity: self.nearest(&owners, at), mention, needs_review: true },
        }
    }

    /// Trong các Người `owners` cùng mang một Tên gọi, những người được nêu tên
    /// trong Tài liệu chứa vị trí `at`: có Lần nhắc từ hai chữ (họ tên) ở đó,
    /// hay chỉ biết Tên gọi (Giá trị gốc một chữ) và có Lần nhắc ở đó. Tài liệu
    /// đó không nêu tên ai trong số họ thì cả `owners`.
    fn named_in_same_document(&self, owners: Vec<EntityId>, at: Position) -> Vec<EntityId> {
        let pages = self.pages_of_document_at(at.0);
        let named_here = |id: &EntityId| {
            self.entities.iter().any(|e| {
                let given_name_only = e.value.split_whitespace().count() < 2;
                e.id == *id
                    && e.mentions.iter().any(|m| {
                        pages.contains(&self.position(m).0)
                            && (given_name_only || m.text.split_whitespace().count() >= 2)
                    })
            })
        };
        let here: Vec<EntityId> = owners.iter().copied().filter(named_here).collect();
        if here.is_empty() { owners } else { here }
    }

    /// Trong `candidates`, Thực thể có Lần nhắc gần nhất phía trước `at`; không
    /// có thì Thực thể có Lần nhắc gần nhất phía sau.
    fn nearest(&self, candidates: &[EntityId], at: Position) -> EntityId {
        let positions = |id: &EntityId| -> Vec<Position> {
            let e = self.entities.iter().find(|e| e.id == *id);
            e.map(|e| e.mentions.iter().map(|m| self.position(m)).collect()).unwrap_or_default()
        };
        let before = candidates.iter().filter_map(|id| positions(id).into_iter().filter(|p| *p < at).max().map(|p| (p, *id)));
        if let Some((_, id)) = before.max() {
            return id;
        }
        let after = candidates.iter().filter_map(|id| positions(id).into_iter().min().map(|p| (p, *id)));
        after.min().map_or(candidates[0], |(_, id)| id)
    }

    fn apply_claims(&mut self, claims: Vec<Claim>) {
        for c in claims {
            let taken = self.entities.iter().any(|e| e.mentions.iter().any(|m| self.same_place(m, &c.mention)));
            if taken || self.rejected.iter().any(|r| self.same_place(r, &c.mention)) {
                continue;
            }
            let Ok(i) = self.index_of(c.entity) else { continue };
            if c.needs_review {
                self.needs_review.insert(self.position(&c.mention));
            }
            self.add_in_order(i, vec![c.mention]);
        }

    }
}

/// Cùng các chữ (không phân biệt hoa thường, bỏ dấu câu): OCR đọc đúng giá trị.
fn same_words(a: &str, b: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
    };
    words(a) == words(b)
}

/// Thực thể được tìm lại theo nguyên giá trị. Không Che đồng loạt: Khu vực (chỉ địa
/// danh trong tên cơ quan nhà nước là Khu vực, cùng địa danh ở chỗ khác thì
/// không); Người chỉ có một chữ (đi theo đường tên gọi, vì tìm chịu lỗi thì "Hiện" khớp cả "điện"); Địa
/// chỉ dưới ba chữ ("Hà Nội" có ở khắp nơi); giá trị dưới bốn ký tự ("15").
fn propagates_by_value(e: &Entity) -> bool {
    if e.entity_type == EntityType::Jurisdiction {
        return false;
    }
    let words = e.value.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).count();
    let chars = e.value.chars().filter(|c| c.is_alphanumeric()).count();
    let enough_words = match e.entity_type {
        EntityType::Person => words >= 2,
        EntityType::Address => words >= 3,
        _ => true,
    };
    enough_words && chars >= 4
}

/// Chữ nào viết hoa đầu (bỏ qua từ không bắt đầu bằng chữ cái).
fn capitals(s: &str) -> Vec<bool> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter_map(|w| w.chars().next().filter(|c| c.is_alphabetic()))
        .map(char::is_uppercase)
        .collect()
}
