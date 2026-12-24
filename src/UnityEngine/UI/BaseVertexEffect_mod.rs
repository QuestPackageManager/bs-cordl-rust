use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+BaseVertexEffect")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "BaseVertexEffect", feature = "UnityEngine+UI+BaseVertexEffect")]
    class BaseVertexEffect: __il::Il2CppObject, contract = BaseVertexEffect_Methods {
        methods {
            abstract(4) fn ModifyVertices(vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
