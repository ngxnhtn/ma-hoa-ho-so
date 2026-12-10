//! Duyệt: gộp, tách, đổi Nhãn che, bỏ cờ Cần duyệt.

use super::{Case, EntityId, MentionRef, Origin};
use crate::{EntityType, Error, Mention, Result};

impl Case {
    /// Gộp Thực thể `from` vào `into`: mọi Lần nhắc chuyển sang `into`, `from`
    /// biến mất. Cờ Cần duyệt giữ nguyên: gộp không trả lời Lần nhắc mơ hồ là của ai.
    pub fn merge(&mut self, from: EntityId, into: EntityId) -> Result<()> {
        self.index_of(into)?;
        if from == into {
            return Ok(());
        }
        let source = self.entities.remove(self.index_of(from)?);
        self.receive(into, source.mentions)
    }

    /// Tách các Lần nhắc ở vị trí `indices` của `from` thành một Thực thể mới
    /// cùng Nhãn che, Nhãn che tự đặt và trạng thái Giữ lại; giá trị là chữ của Lần nhắc đầu.
    /// Người dùng đã chọn từng Lần nhắc, nên chúng hết Cần duyệt.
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
        let (entity_type, category, kept) = (source.entity_type, source.category.clone(), source.kept);
        if source.mentions.is_empty() {
            self.entities.remove(i);
        }
        let value = moved[0].text.clone();
        let entity = self.insert(entity_type, value, Vec::new(), Origin::User);
        entity.category = category;
        entity.kept = kept;
        let id = entity.id;
        self.confirm(&moved);
        self.receive(id, moved)?;
        Ok(id)
    }

    /// Đổi Nhãn che. Nhãn che tự đặt chỉ có nghĩa với Nhãn che Khác nên bị bỏ khi đổi sang Nhãn che khác.
    pub fn set_entity_type(&mut self, id: EntityId, entity_type: EntityType) -> Result<()> {
        let e = self.entity_mut(id)?;
        e.entity_type = entity_type;
        if entity_type != EntityType::Other {
            e.category = None;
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
        let before = (e.entity_type, e.category.clone());
        self.set_entity_type(id, entity_type)?;
        if entity_type == EntityType::Other {
            self.set_category(id, category.unwrap_or_default())?;
        }
        if let Err(clash) = self.set_custom_label(id, custom_label) {
            let e = self.entity_mut(id)?;
            (e.entity_type, e.category) = before;
            return Err(clash);
        }
        Ok(())
    }

    /// Người dùng xác nhận Lần nhắc đúng là của Thực thể này: bỏ cờ Cần duyệt.
    pub fn mark_reviewed(&mut self, at: MentionRef) -> Result<()> {
        let e = &self.entities[self.index_of(at.entity)?];
        let m = e.mentions.get(at.index).ok_or(Error::InvalidMention)?.clone();
        self.confirm(std::slice::from_ref(&m));
        Ok(())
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
