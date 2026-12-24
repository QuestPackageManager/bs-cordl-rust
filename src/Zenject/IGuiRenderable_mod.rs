use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IGuiRenderable")]
cordl_type! {
    #[il2cpp("Zenject", "IGuiRenderable", feature = "Zenject+IGuiRenderable")]
    interface IGuiRenderable, contract = IGuiRenderable_Methods {
        methods {
            virtual(0) fn GuiRender();
        }
    }
}
