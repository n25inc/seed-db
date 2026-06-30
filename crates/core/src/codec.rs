use crate::types::{CollectionName, DocId};

const META_PREFIX: &[u8] = b"meta:collection:";
const DOC_PREFIX: &[u8] = b"doc:";

/// Encode catalog metadata key for a collection.
pub fn collection_meta_key(name: &CollectionName) -> Vec<u8> {
    let mut key = META_PREFIX.to_vec();
    key.extend_from_slice(name.as_str().as_bytes());
    key
}

/// Encode document primary key: `doc:<collection>:<doc_id>`.
pub fn doc_key(collection: &CollectionName, doc_id: &DocId) -> Vec<u8> {
    let mut key = DOC_PREFIX.to_vec();
    key.extend_from_slice(collection.as_str().as_bytes());
    key.push(b':');
    key.extend_from_slice(doc_id.as_str().as_bytes());
    key
}

/// Inclusive scan range for all documents in a collection.
pub fn doc_scan_range(collection: &CollectionName) -> (Vec<u8>, Vec<u8>) {
    let start = doc_key(collection, &DocId::new(""));
    let mut end = DOC_PREFIX.to_vec();
    end.extend_from_slice(collection.as_str().as_bytes());
    end.push(b':');
    end.push(0xff);
    (start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doc_keys_are_ordered_within_collection() {
        let collection = CollectionName::new("users");
        let a = doc_key(&collection, &DocId::new("a"));
        let b = doc_key(&collection, &DocId::new("b"));
        assert!(a < b);
    }
}
