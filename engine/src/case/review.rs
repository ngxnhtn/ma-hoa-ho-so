//! Duyệt: gộp, tách, đổi Loại Thực thể, bỏ cờ Cần duyệt.

use super::{Case, Entity, EntityId, MentionRef, Origin};
use crate::{EntityType, Error, Mention, Result};

impl Case {
    /// Gộp Thực thể `from` vào `into`: mọi Lần nhắc chuyển sang `into`, `from`
    /// biến mất. Người dùng đã quyết định, nên các Lần nhắc chuyển đi hết Cần duyệt.
    pub fn merge(&mut self, from: EntityId, into: EntityId) -> Result<()> {
        self.index_of(into)?;
        if from == into {
            return Ok(());
        }
        let source = self.entities.remove(self.index_of(from)?);
        self.receive(into, source.mentions)
    }

    /// Tách các Lần nhắc ở vị trí `indices` của `from` thành một Thực thể mới
    /// cùng Loại, Tên loại và trạng thái Giữ lại; giá trị là chữ của Lần nhắc đầu.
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
        self.receive(id, moved)?;
        Ok(id)
    }

    /// Đổi Loại thực thể. Tên loại chỉ có nghĩa với Loại Khác nên bị bỏ khi đổi sang Loại khác.
    pub fn set_entity_type(&mut self, id: EntityId, entity_type: EntityType) -> Result<()> {
        let e = self.entity_mut(id)?;
        e.entity_type = entity_type;
        if entity_type != EntityType::Other {
            e.category = None;
        }
        Ok(())
    }

    /// Người dùng xác nhận Lần nhắc đúng là của Thực thể này: bỏ cờ Cần duyệt.
    pub fn mark_reviewed(&mut self, at: MentionRef) -> Result<()> {
        let e = &self.entities[self.index_of(at.entity)?];
        let m = e.mentions.get(at.index).ok_or(Error::InvalidMention)?;
        let position = self.position(m);
        self.needs_review.remove(&position);
        Ok(())
    }

    /// Gắn các Lần nhắc (đã tách khỏi Thực thể cũ) vào `into`, bỏ cờ Cần duyệt.
    fn receive(&mut self, into: EntityId, mentions: Vec<Mention>) -> Result<()> {
        for m in &mentions {
            self.needs_review.remove(&self.position(m));
        }
        let i = self.index_of(into)?;
        let mut all = std::mem::take(&mut self.entities[i].mentions);
        all.extend(mentions);
        all.sort_by_key(|m| self.position(m));
        self.entities[i].mentions = all;
        Ok(())
    }

    fn index_of(&self, id: EntityId) -> Result<usize> {
        self.entities.iter().position(|e: &Entity| e.id == id).ok_or(Error::UnknownEntity(id))
    }
}
