use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+AspTypePropertyAttribute")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "AspTypePropertyAttribute", feature = "JetBrains+Annotations+AspTypePropertyAttribute")]
    class AspTypePropertyAttribute: crate::System::Attribute {
        fields {
            pub _CreateConstructorReferences_k__BackingField: bool,
        }
        methods {
            ctor fn New(createConstructorReferences: bool);
            inst fn _ctor(createConstructorReferences: bool) = ".ctor";
            inst fn get_CreateConstructorReferences() -> bool;
            inst fn set_CreateConstructorReferences(value: bool);
        }
    }
}
