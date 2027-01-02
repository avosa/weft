import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "CallPulse",
  props: {
    tint: { type: null, required: false, default: "var(--weft-color-ink)" }
  },
  setup(__props) {
    const props = __props;
    const breath = useWeftLoop("var(--weft-duration-liquid)", "back");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-call-pulse weft-vstack",
        style: _normalizeStyle({
          width: "8px",
          height: "8px",
          background: props.tint,
          opacity: 1 - _unref(breath) * 0.6,
          "border-radius": "var(--weft-radius-pill)",
          "justify-content": "center"
        }),
        "aria-hidden": "true"
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
