use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+UnityExtension+ButtonAttribute")]
cordl_type! {
    #[il2cpp("BGLib.UnityExtension", "ButtonAttribute", feature = "BGLib+UnityExtension+ButtonAttribute")]
    class ButtonAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(title: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(title: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
