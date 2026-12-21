use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+GuiRenderableManager")]
cordl_type! {
    #[il2cpp("Zenject", "GuiRenderableManager", feature = "Zenject+GuiRenderableManager")]
    class GuiRenderableManager: __il::Il2CppObject {
        fields {
            pub _renderables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::GuiRenderableManager_RenderableInfo>>>,
        }
        types {
            #[cfg(feature = "Zenject+GuiRenderableManager+RenderableInfo")]
            pub RenderableInfo = crate::Zenject::GuiRenderableManager_RenderableInfo;
        }
        methods {
            ctor fn New(renderables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IGuiRenderable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>);
            inst fn OnGui();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(renderables: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IGuiRenderable>>>, priorities: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::ModestTree::Util::ValuePair_2<__il::Gc<crate::System::Type>, i32>>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+GuiRenderableManager+RenderableInfo")]
cordl_type! {
    #[il2cpp("Zenject", "GuiRenderableManager/RenderableInfo", feature = "Zenject+GuiRenderableManager+RenderableInfo")]
    class GuiRenderableManager_RenderableInfo: __il::Il2CppObject {
        fields {
            pub Renderable: __il::Gc<crate::Zenject::IGuiRenderable>,
            pub Priority: i32,
        }
        methods {
            ctor fn New(renderable: __il::Gc<crate::Zenject::IGuiRenderable>, priority: i32);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(renderable: __il::Gc<crate::Zenject::IGuiRenderable>, priority: i32) = ".ctor";
        }
    }
}
