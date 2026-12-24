use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GuiRenderer")]
cordl_type! {
    #[il2cpp("Zenject", "GuiRenderer", feature = "Zenject+GuiRenderer")]
    class GuiRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _renderableManager: __il::Gc<crate::Zenject::GuiRenderableManager>,
        }
        methods {
            inst fn Construct(renderableManager: __il::Gc<crate::Zenject::GuiRenderableManager>);
            ctor fn New();
            inst fn OnGUI();
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            static fn __zenInjectMethod0(P_0: __il::Gc<__il::Il2CppObject>, P_1: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
