//! Duyệt: gộp, tách, đổi Nhãn che, bỏ cờ Chưa chắc.

use super::{Case, EntityId, MentionRef, Origin};
use crate::{EntityType, Error, Mention, Result, fold};

impl Case {
    /// Gộp nhiều Thực thể `ids` vào Thực thể `into`: mọi Lần nhắc chuyển sang
    /// `into`, các Thực thể nguồn biến mất. `into` có trong `ids` thì bỏ qua
    /// chính nó; id trùng trong `ids` chỉ tính một lần. Id lạ, hoặc có Thực thể
    /// khác trạng thái Giữ lại với `into`, thì không đổi gì.
    pub fn merge_many(&mut self, ids: &[EntityId], into: EntityId) -> Result<()> {
        let into_index = self.index_of(into)?;
        let unique = self.unique_valid_ids(ids)?;
        let kept = self.entities[into_index].kept;
        for &id in &unique {
            let i = self.index_of(id)?;
            if self.entities[i].kept != kept {
                return Err(Error::MixedKept);
            }
        }
        for id in unique {
            if id != into {
                self.merge(id, into)?;
            }
        }
        Ok(())
    }

    /// Đổi Nhãn che cho nhiều Thực thể cùng lúc. Id lạ thì không đổi gì.
    pub fn set_entity_type_many(&mut self, ids: &[EntityId], entity_type: EntityType) -> Result<()> {
        for id in self.unique_valid_ids(ids)? {
            self.set_entity_type(id, entity_type)?;
        }
        Ok(())
    }

    /// Gộp Thực thể `from` vào `into`: mọi Lần nhắc chuyển sang `into`, `from`
    /// biến mất. Cờ Chưa chắc giữ nguyên: gộp không trả lời Lần nhắc mơ hồ là của ai.
    /// Vai trò và màu che giữ của `into`; `into` chưa có thì nhận của `from`.
    /// Không gộp Thực thể Giữ lại với Thực thể đang che (Lần nhắc nguồn sẽ hết che).
    pub fn merge(&mut self, from: EntityId, into: EntityId) -> Result<()> {
        let from_index = self.index_of(from)?;
        let into_index = self.index_of(into)?;
        if from == into {
            return Ok(());
        }
        if self.entities[from_index].kept != self.entities[into_index].kept {
            return Err(Error::MixedKept);
        }
        let source = self.entities.remove(from_index);
        let into_index = self.index_of(into)?;
        if self.entities[into_index].role.is_none() {
            self.entities[into_index].role = source.role;
        }
        if self.entities[into_index].color.is_none() {
            self.entities[into_index].color = source.color;
        }
        self.receive(into, source.mentions)
    }

    /// Tách các Lần nhắc ở vị trí `indices` của `from` thành một Thực thể mới
    /// cùng Nhãn che, Nhãn che tự đặt, trạng thái Giữ lại và màu che; giá trị là chữ của Lần nhắc đầu.
    /// Vai trò riêng không sao chép (Thực thể mới là người chưa xác định vai trò).
    /// Người dùng đã chọn từng Lần nhắc, nên chúng hết Chưa chắc.
    pub fn split(&mut self, from: EntityId, indices: &[usize]) -> Result<EntityId> {
        let i = self.index_of(from)?;
        if indices.is_empty() {
            return Err(Error::NothingToAdd);
        }
        if indices.iter().any(|&k| k >= self.entities[i].mentions.len()) {
            return Err(Error::InvalidMention);
        }
        let source = &mut self.entities[i];
        let mut moved: Vec<Mention> = Vec::new();
        for (k, m) in std::mem::take(&mut source.mentions).into_iter().enumerate() {
            if indices.contains(&k) { moved.push(m) } else { source.mentions.push(m) }
        }
        let (entity_type, category, kept, color) = (source.entity_type, source.category.clone(), source.kept, source.color);
        if source.mentions.is_empty() {
            self.entities.remove(i);
        }
        let value = moved[0].text.clone();
        let entity = self.insert(entity_type, value, Vec::new(), Origin::User);
        entity.category = category;
        entity.kept = kept;
        entity.color = color;
        let id = entity.id;
        self.confirm(&moved);
        self.receive(id, moved)?;
        Ok(id)
    }

    /// Đổi Nhãn che. Nhãn che tự đặt chỉ có nghĩa với Nhãn che Khác nên bị bỏ khi đổi sang Nhãn che khác.
    /// Vai trò chỉ có nghĩa với Người nên bị bỏ khi đổi sang Nhãn che khác.
    pub fn set_entity_type(&mut self, id: EntityId, entity_type: EntityType) -> Result<()> {
        let e = self.entity_mut(id)?;
        e.entity_type = entity_type;
        if entity_type != EntityType::Other {
            e.category = None;
        }
        if entity_type != EntityType::Person {
            e.role = None;
        }
        Ok(())
    }

    /// Sửa Thực thể: Nhãn che, Nhãn che tự đặt (chỉ dùng cho Nhãn che Khác) và Tên nhãn tuỳ chỉnh
    /// (`None` hoặc rỗng: Tên nhãn tự động). Tên nhãn trùng với Thực thể khác (tính cả
    /// việc đánh số lại sau khi đổi Nhãn che) thì không đổi gì.
    pub fn edit_entity(
        &mut self,
        id: EntityId,
        entity_type: EntityType,
        category: Option<&str>,
        custom_label: Option<&str>,
    ) -> Result<()> {
        let e = self.entity_mut(id)?;
        let before = (e.entity_type, e.category.clone(), e.role.clone());
        self.set_entity_type(id, entity_type)?;
        if entity_type == EntityType::Other {
            self.set_category(id, category.unwrap_or_default())?;
        }
        if let Err(clash) = self.set_custom_label(id, custom_label) {
            let e = self.entity_mut(id)?;
            (e.entity_type, e.category, e.role) = before;
            return Err(clash);
        }
        Ok(())
    }

    /// Người dùng xác nhận Lần nhắc đúng là của Thực thể này: hết Chưa chắc.
    pub fn mark_reviewed(&mut self, at: MentionRef) -> Result<()> {
        self.move_mention(at, at.entity)
    }

    /// Người dùng chọn Lần nhắc `at` là của Thực thể `to`: chuyển sang đó (khi
    /// khác Thực thể đang giữ nó), hết Chưa chắc, và Che đồng loạt không gắn cờ
    /// lại. Thực thể cũ hết Lần nhắc thì bị bỏ.
    pub fn move_mention(&mut self, at: MentionRef, to: EntityId) -> Result<()> {
        self.index_of(to)?;
        let i = self.index_of(at.entity)?;
        let m = self.entities[i].mentions.get(at.index).ok_or(Error::InvalidMention)?.clone();
        self.confirm(std::slice::from_ref(&m));
        if to == at.entity {
            return Ok(());
        }
        self.entities[i].mentions.remove(at.index);
        if self.entities[i].mentions.is_empty() {
            self.entities.remove(i);
        }
        self.receive(to, vec![m])
    }

    /// Ghi tên một Người để chờ: thêm Tài liệu (hay OCR xong) nhắc tới tên đó
    /// thì tự nở thành Thực thể mang vai trò đã ghi, đúng luật Che đồng loạt.
    /// Tên trống thì từ chối; trùng tên chờ (kể cả khác hoa thường, dấu) thì từ
    /// chối; đã có Thực thể Người cùng tên thì gán vai trò cho nó, không chờ.
    pub fn add_wanted(&mut self, name: &str, role: Option<&str>) -> Result<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(Error::EmptyWanted);
        }
        if self.wanted.iter().any(|w| fold(&w.name) == fold(name)) {
            return Err(Error::DuplicateWanted(name.to_string()));
        }
        if let Some(id) =
            self.entities.iter().find(|e| e.entity_type == EntityType::Person && fold(&e.value) == fold(name)).map(|e| e.id)
        {
            let role = role.map(str::trim).filter(|r| !r.is_empty());
            if let Some(role) = role {
                self.set_role(id, Some(role))?;
            }
            return Ok(());
        }
        let role = role.map(str::trim).filter(|r| !r.is_empty()).map(str::to_string);
        self.wanted.push(crate::WantedPerson { name: name.to_string(), role });
        self.check_wanted();
        Ok(())
    }

    /// Bỏ một người chờ (gõ sai tên, không cần nữa): khớp tên đã ghi, kể cả
    /// khác hoa thường, dấu (giống luật chặn trùng khi ghi).
    pub fn remove_wanted(&mut self, name: &str) -> Result<()> {
        let trimmed = name.trim();
        let i = self
            .wanted
            .iter()
            .position(|w| fold(&w.name) == fold(trimmed))
            .ok_or_else(|| Error::UnknownWanted(trimmed.to_string()))?;
        self.wanted.remove(i);
        Ok(())
    }

    /// Những người đang chờ Tài liệu nhắc tới.
    pub fn wanted(&self) -> &[crate::WantedPerson] {
        &self.wanted
    }

    /// Soát người chờ sau khi Hồ sơ có thêm chữ (Tài liệu mới, OCR xong, hay vừa
    /// ghi tên): trúng thì nở thành Thực thể. Không làm gì khi đang đánh dấu
    /// Dữ liệu chuẩn (mọi Lần nhắc đều do người đánh dấu chọn).
    pub(crate) fn check_wanted(&mut self) {
        if self.marking_ground_truth {
            return;
        }
        let mut i = 0;
        while i < self.wanted.len() {
            if self.spawn_wanted(&self.wanted[i].clone()) {
                self.wanted.remove(i);
            } else {
                i += 1;
            }
        }
    }

    /// Nở một người chờ thành Thực thể khi văn bản nhắc tới tên đó: chèn Thực
    /// thể tạm rồi chạy Che đồng loạt; không trúng thì trả mọi thứ về như cũ
    /// (kể cả cờ Chưa chắc và Thực thể vừa bị hút mất). Trúng mà vai trò đã ghi
    /// thì gán luôn. Trả về có nở hay không.
    fn spawn_wanted(&mut self, person: &crate::WantedPerson) -> bool {
        let saved_entities = self.entities.clone();
        let saved_review = self.needs_review.clone();
        let saved_next_id = self.next_id;
        let id = self.insert(EntityType::Person, person.name.clone(), Vec::new(), Origin::User).id;
        self.propagate();
        let got = self.entities.iter().any(|e| e.id == id && !e.mentions.is_empty());
        if !got {
            self.entities = saved_entities;
            self.needs_review = saved_review;
            self.next_id = saved_next_id;
            return false;
        }
        if let Some(role) = &person.role {
            if let Ok(i) = self.index_of(id) {
                self.entities[i].role = Some(role.clone());
            }
        }
        true
    }

    /// Người dùng đã quyết định các Lần nhắc này thuộc Thực thể nào.
    fn confirm(&mut self, mentions: &[Mention]) {
        for m in mentions {
            let at = self.position(m);
            self.needs_review.remove(&at);
            self.confirmed.insert(at);
        }
    }

    /// Gắn các Lần nhắc (đã tách khỏi Thực thể cũ) vào `into`.
    fn receive(&mut self, into: EntityId, mentions: Vec<Mention>) -> Result<()> {
        let i = self.index_of(into)?;
        self.add_in_order(i, mentions);
        Ok(())
    }
}
