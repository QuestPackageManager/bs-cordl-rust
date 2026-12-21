use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+CollectionAccessAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "CollectionAccessAttribute", feature = "JetBrains+Annotations+CollectionAccessAttribute")]
    class CollectionAccessAttribute: crate::System::Attribute {
        fields {
            pub _CollectionAccessType_k__BackingField: crate::JetBrains::Annotations::CollectionAccessType,
        }
        methods {
            ctor fn New(collectionAccessType: crate::JetBrains::Annotations::CollectionAccessType);
            inst fn _ctor(collectionAccessType: crate::JetBrains::Annotations::CollectionAccessType) = ".ctor";
        }
    }
}
