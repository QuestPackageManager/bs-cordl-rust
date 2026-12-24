use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IVertexModifier")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IVertexModifier", feature = "UnityEngine+UI+IVertexModifier")]
    interface IVertexModifier, contract = IVertexModifier_Methods {
        methods {
            virtual(0) fn ModifyVertices(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
        }
    }
}
