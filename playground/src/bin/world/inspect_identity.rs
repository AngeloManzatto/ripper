//-----------------------------------------------------
// Libraries
//-----------------------------------------------------

use ripper::ripper::core::runtime_id::IdAllocator;
use ripper::ripper::core::namespace::{NamespaceAuthority};

use ripper::ripper::content::ids::{EntityDefId, TerrainDefId};
use ripper::ripper::world::entity::Entity;


//-----------------------------------------------------
// Main
//-----------------------------------------------------

fn main() {

    //-------------------------------------------------
    // Challenge 1 — Definition identities
    //-------------------------------------------------

    // Create an EntityDefId and a TerrainDefId, both with numerical value 0.
    let entity_def_id = EntityDefId::new(0);
    let terrain_def_id = TerrainDefId::new(0);

    println!("Entity definition id: {:?}", entity_def_id);
    println!("Terrain definition id: {:?}", terrain_def_id);

    //-------------------------------------------------
    // Challenge 2 — Namespace authority
    //-------------------------------------------------

    // Create a namespace authority and allocate two namespaces from it.
    let mut namespace_authority_1  = NamespaceAuthority::new();

    let namespace_a = {
        let token = namespace_authority_1.allocate().unwrap();
        token.id()
    };

    let namespace_b = {
        let token = namespace_authority_1.allocate().unwrap();
        token.id()
    };

    println!("Namespace Authority: {:?}", namespace_authority_1);
    println!("Namespace a Id: {:?}", namespace_a);
    println!("Namespace b Id: {:?}", namespace_b);

    //-------------------------------------------------
    // Challenge 3 — Runtime identity allocation
    //-------------------------------------------------

    // Use one namespace to create an allocator for entity runtime identities.

    let mut namespace_authority = NamespaceAuthority::new();
    let token = namespace_authority.allocate().unwrap();

    let mut entity_id_allocator = IdAllocator::<Entity>::new(token);

    let entity_id_a = entity_id_allocator.allocate().unwrap();
    let entity_id_b = entity_id_allocator.allocate().unwrap();
    let entity_id_c = entity_id_allocator.allocate().unwrap();

    println!("Entity A: local value {:?}", entity_id_a.value());
    println!("Entity B: local value {:?}", entity_id_b.value());
    println!("Entity C: local value {:?}", entity_id_c.value());

    //Print each complete runtime identity.
    println!("Entity A: {:?}", entity_id_a);
    println!("Entity B: {:?}", entity_id_b);
    println!("Entity C: {:?}", entity_id_c);

    // Compare their namespaces.
    println!("Entity A namespace equals B: {}", entity_id_a.namespace() == entity_id_b.namespace());
    println!("Entity A namespace equals C: {}", entity_id_a.namespace() == entity_id_c.namespace());
    println!("Entity C namespace equals B: {}", entity_id_b.namespace() == entity_id_c.namespace());

    // Compare the identities with one another.
    println!("Entity A equals B: {}", entity_id_a == entity_id_b);
    println!("Entity A equals C: {}", entity_id_a == entity_id_c);
    println!("Entity C equals B: {}", entity_id_b == entity_id_c);

    //-------------------------------------------------
    // Challenge 4 — The identity ambiguity problem
    //
    // Create two independent entity identity allocators using different namespaces.
    // Allocate one entity identity from each allocator.
    //-------------------------------------------------

    // Entity ID Allocation A
    let mut namespace_authority_a = NamespaceAuthority::new();
    let token_a = namespace_authority_a.allocate().unwrap();

    let mut entity_id_allocator_a = IdAllocator::<Entity>::new(token_a);

    // Entity ID Allocation B
    let mut namespace_authority_b = NamespaceAuthority::new();
    let token_b = namespace_authority_b.allocate().unwrap();

    let mut entity_id_allocator_b = IdAllocator::<Entity>::new(token_b);

    let entity_id_aa = entity_id_allocator_a.allocate().unwrap();
    let entity_id_bb = entity_id_allocator_b.allocate().unwrap();

    //Print each complete runtime identity.
    println!("Entity A: {:?}", entity_id_aa);
    println!("Entity B: {:?}", entity_id_bb);

    // Compare their numerical values.
    println!("Entity A value equals B: {}", entity_id_aa.value() == entity_id_bb.value());

    // Compare their complete runtime identities.
    println!("Entity A equals B: {}", entity_id_aa == entity_id_bb);

    //-------------------------------------------------
    // Challenge 5 — Rust ownership and identity tokens
    //
    // Try using the same namespace token to initialize two separate identity allocators.
    //-------------------------------------------------

    let mut namepace_authority_5 = NamespaceAuthority::new();
    let token_5 = namepace_authority_5.allocate().unwrap();

    // Does not compile because "move" ownership avoid duplicated token
    
    //let id_allocator_5a = IdAllocator::<Entity>::new(token_5);
    //let id_allocator_5b = IdAllocator::<Entity>::new(token_5);

}