use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+RegisterGenericJobTypeAttribute")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "RegisterGenericJobTypeAttribute", feature = "Unity+Jobs+RegisterGenericJobTypeAttribute")]
    class RegisterGenericJobTypeAttribute: crate::System::Attribute {
        fields {
            pub ConcreteType: __il::Gc<crate::System::Type>,
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
