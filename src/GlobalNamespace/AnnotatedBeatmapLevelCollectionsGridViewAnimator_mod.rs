use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AnnotatedBeatmapLevelCollectionsGridViewAnimator")]
cordl_type! {
    #[il2cpp("", "AnnotatedBeatmapLevelCollectionsGridViewAnimator", feature = "AnnotatedBeatmapLevelCollectionsGridViewAnimator")]
    class AnnotatedBeatmapLevelCollectionsGridViewAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _viewportTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _contentTransform: __il::Gc<crate::UnityEngine::RectTransform>,
            pub _transitionDuration: f32,
            pub _easeType: crate::GlobalNamespace::EaseType,
            pub _padding: f32,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _columnWidth: f32,
            pub _rowHeight: f32,
            pub _visibleColumnCount: i32,
            pub _columnCount: i32,
            pub _rowCount: i32,
            pub _selectedColumn: i32,
            pub _selectedRow: i32,
            pub _viewportSizeTween: __il::Gc<crate::Tweening::Vector2Tween>,
            pub _contentPositionTween: __il::Gc<crate::Tweening::Vector2Tween>,
        }
        methods {
            inst fn AnimateClose(selectedColumn: i32, selectedRow: i32, animated: bool);
            inst fn AnimateOpen(animated: bool);
            inst fn DespawnAllActiveTweens();
            inst fn GetContentXOffset() -> f32;
            inst fn GetContentYOffset() -> f32;
            inst fn Init(columnWidth: f32, rowHeight: f32, columnCount: i32, rowCount: i32, visibleColumnCount: i32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn ScrollToRowIdxInstant(selectedColumn: i32, selectedRow: i32);
            inst fn _AnimateClose_b__19_0(_cordl_size: crate::UnityEngine::Vector2) = "<AnimateClose>b__19_0";
            inst fn _AnimateClose_b__19_1() = "<AnimateClose>b__19_1";
            inst fn _AnimateClose_b__19_2(pos: crate::UnityEngine::Vector2) = "<AnimateClose>b__19_2";
            inst fn _AnimateClose_b__19_3() = "<AnimateClose>b__19_3";
            inst fn _AnimateOpen_b__18_0(_cordl_size: crate::UnityEngine::Vector2) = "<AnimateOpen>b__18_0";
            inst fn _AnimateOpen_b__18_1() = "<AnimateOpen>b__18_1";
            inst fn _AnimateOpen_b__18_2(pos: crate::UnityEngine::Vector2) = "<AnimateOpen>b__18_2";
            inst fn _AnimateOpen_b__18_3() = "<AnimateOpen>b__18_3";
            inst fn _ctor() = ".ctor";
        }
    }
}
