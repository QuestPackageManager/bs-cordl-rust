use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Microsoft+CodeAnalysis+EmbeddedAttribute")]
cordl_type! {
    #[il2cpp("Microsoft.CodeAnalysis", "EmbeddedAttribute", feature = "Microsoft+CodeAnalysis+EmbeddedAttribute")]
    class EmbeddedAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
