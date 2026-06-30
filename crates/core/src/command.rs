use serde_json::Value;

use crate::types::{CollectionName, CollectionOptions, DocId};

/// Internal database commands.
#[derive(Debug, Clone)]
pub enum Command {
    CreateCollection {
        name: CollectionName,
        options: CollectionOptions,
    },
    InsertDocument {
        collection: CollectionName,
        doc_id: DocId,
        document: Value,
    },
    GetDocument {
        collection: CollectionName,
        doc_id: DocId,
    },
    DeleteDocument {
        collection: CollectionName,
        doc_id: DocId,
    },
    ScanCollection {
        collection: CollectionName,
    },
}
