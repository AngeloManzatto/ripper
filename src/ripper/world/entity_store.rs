//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use crate::ripper::core::store::Store;
use crate::ripper::world::entity::Entity;

//-----------------------------------------------------
// EntityStore
//-----------------------------------------------------

///
/// # Examples
///
/// ```
/// use ripper::ripper::core::namespace::NamespaceAuthority;
/// use ripper::ripper::content::ids::EntityDefId;
/// use ripper::ripper::core::position::Position;
/// use ripper::ripper::world::entity::Entity;
/// use ripper::ripper::world::ids::EntityId;
/// use ripper::ripper::world::entity_store::EntityStore;
/// 
/// let mut authority = NamespaceAuthority::new();
/// let token = authority.allocate().unwrap();
/// let mut store = EntityStore::new(token);
///
/// let entity = Entity::new(
///     EntityDefId::new(0),
///     Position::new(3, 5),
/// );
///
/// let id: EntityId = store.insert(entity).unwrap();
///
/// assert_eq!(store.len(), 1);
/// assert_eq!(
///     store.get(id).unwrap().position(),
///     Position::new(3, 5),
/// );
/// ```
pub type EntityStore = Store<Entity>;