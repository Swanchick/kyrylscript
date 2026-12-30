use ks_vm::{
    VMResult,
    gcs::{Collection, CollectionSlot, GCS, Stack},
    types::Slot,
};

#[test]
fn add_collection_simple() -> VMResult<()> {
    let mut gcs = GCS::new();

    let slot = CollectionSlot {
        slot: Collection::Collection(Stack::new()),
        owners: 0,
    };

    let collection_id = gcs.register(slot)?;

    assert_eq!(collection_id, 0);
    assert_eq!(gcs.collections.len(), 1);
    assert_eq!(gcs.collection(collection_id)?.owners, 1);

    Ok(())
}

#[test]
fn add_collection_with_free_storage() -> VMResult<()> {
    let mut gcs = GCS {
        collections: vec![None],
        free_collections: vec![0],
    };

    let slot = CollectionSlot {
        slot: Collection::Collection(Stack::new()),
        owners: 0,
    };

    let collection_id = gcs.register(slot)?;

    assert_eq!(collection_id, 0);
    assert_eq!(gcs.collections.len(), 1);
    assert_eq!(gcs.collection(collection_id)?.owners, 1);

    Ok(())
}

#[test]
fn free_storage_if_one() -> VMResult<()> {
    let slot = CollectionSlot {
        slot: Collection::Collection(Stack::new()),
        owners: 1,
    };

    let mut gcs = GCS {
        collections: vec![Some(slot)],
        free_collections: Vec::new(),
    };

    gcs.free(0)?;

    assert_eq!(gcs.collections.len(), 1);
    assert_eq!(gcs.collections.get(0).unwrap(), &None);
    assert_eq!(gcs.free_collections.len(), 1);
    assert_eq!(gcs.free_collections[0], 0);

    Ok(())
}

#[test]
fn free_storage_if_two() -> VMResult<()> {
    let slot = CollectionSlot {
        slot: Collection::Collection(Stack::new()),
        owners: 2,
    };

    let test_slot = CollectionSlot {
        slot: Collection::Collection(Stack::new()),
        owners: 1,
    };

    let mut gcs = GCS {
        collections: vec![Some(slot)],
        free_collections: Vec::new(),
    };

    gcs.free(0)?;

    assert_eq!(gcs.collections.len(), 1);
    assert_eq!(
        gcs.collections.get(0).unwrap().as_ref().unwrap(),
        &test_slot
    );
    assert_eq!(gcs.free_collections.len(), 0);

    Ok(())
}
