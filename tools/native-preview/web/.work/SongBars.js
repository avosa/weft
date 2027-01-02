import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-song-bars weft-hstack",
  style: { "align-items": "flex-end", gap: "var(--weft-space-xxs)", height: "18px" },
  "aria-hidden": "true"
};
import { ref } from "vue";
import SoundBar from "./SoundBar.js";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "SongBars",
  props: {
    playing: { type: Boolean, required: false, default: false },
    tint: { type: null, required: false, default: "var(--weft-color-accent)" }
  },
  setup(__props) {
    const props = __props;
    const first = useWeftLoop("var(--weft-duration-spring)", "back");
    const second = useWeftLoop("var(--weft-duration-spring)", "back", "var(--weft-duration-tint)");
    const third = useWeftLoop("var(--weft-duration-spring)", "back", "var(--weft-duration-place)");
    const fourth = useWeftLoop("var(--weft-duration-spring)", "back", "var(--weft-duration-liquid)");
    const fifth = useWeftLoop("var(--weft-duration-spring)", "back", "var(--weft-duration-spring)");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(SoundBar, {
          tint: props.tint,
          through: props.playing ? _unref(first) : 0
        }, null, 8, ["tint", "through"]),
        _createVNode(SoundBar, {
          tint: props.tint,
          through: props.playing ? _unref(second) : 0
        }, null, 8, ["tint", "through"]),
        _createVNode(SoundBar, {
          tint: props.tint,
          through: props.playing ? _unref(third) : 0
        }, null, 8, ["tint", "through"]),
        _createVNode(SoundBar, {
          tint: props.tint,
          through: props.playing ? _unref(fourth) : 0
        }, null, 8, ["tint", "through"]),
        _createVNode(SoundBar, {
          tint: props.tint,
          through: props.playing ? _unref(fifth) : 0
        }, null, 8, ["tint", "through"])
      ]);
    };
  }
});
