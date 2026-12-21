use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DomainReloadInitOutsourceAttribute")]
cordl_type! {
    #[il2cpp("", "DomainReloadInitOutsourceAttribute", feature = "DomainReloadInitOutsourceAttribute")]
    class DomainReloadInitOutsourceAttribute: crate::System::Attribute {
        fields {
            pub _OutsourceType_k__BackingField: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(outsourceType: __il::Gc<crate::System::Type>);
            inst fn _ctor(outsourceType: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_OutsourceType() -> __il::Gc<crate::System::Type>;
        }
    }
}
