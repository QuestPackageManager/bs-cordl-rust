use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+IColorStyledComponent")]
cordl_type! {
    #[il2cpp("HMUI", "IColorStyledComponent", feature = "HMUI+IColorStyledComponent")]
    interface IColorStyledComponent, contract = IColorStyledComponent_Methods {
        methods {
            virtual(2) fn LerpColorStyle(from: __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>, to: __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>, t: f32);
            virtual(1) fn UpdateColorStyle(colorStyle: __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>);
            virtual(0) fn get_colorStyle() -> __il::Gc<crate::GlobalNamespace::IReadOnlyColorStyle>;
        }
    }
}
