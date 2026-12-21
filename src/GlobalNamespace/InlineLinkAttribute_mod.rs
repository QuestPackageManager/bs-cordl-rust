use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_InlineLinkAttribute")]
cordl_type! {
    #[il2cpp("", "InlineLinkAttribute", feature = "InlineLinkAttribute")]
    class InlineLinkAttribute: crate::UnityEngine::PropertyAttribute {
        fields {
            pub DocumentationURL: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(documentationURL: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(documentationURL: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
