import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "MarkMoment",
  props: {
    taken: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    const landed = useWeftLoop("var(--weft-duration-liquid)", "once");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-mark-moment weft-hstack",
        style: _normalizeStyle({
          width: "44px",
          height: "44px",
          background: props.taken ? "var(--weft-color-fgSubtle)" : "var(--weft-color-iris)",
          "border-radius": "var(--weft-radius-pill)",
          opacity: props.taken ? 0.85 : 1,
          transform: `rotate(${props.taken ? 0 : -(12 + _unref(landed) * 12)}deg) scale(${props.taken ? 1.06 - _unref(landed) * 0.06 : 0.4 + _unref(landed) * 0.6})`,
          "justify-content": "center"
        })
      }, [
        _createVNode(Icon, {
          name: "check",
          tint: "var(--weft-color-onAccent)",
          size: 13
        })
      ], 4);
    };
  }
});
