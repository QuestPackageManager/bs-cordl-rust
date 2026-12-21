use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+ShapeAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "ShapeAttribute", feature = "UnityEngine+ProBuilder+Shapes+ShapeAttribute")]
    class ShapeAttribute: crate::System::Attribute {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(n: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(n: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
