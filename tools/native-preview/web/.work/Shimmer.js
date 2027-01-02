import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "Shimmer",
  props: {
    radius: { type: null, required: false, default: "var(--weft-radius-sm)" }
  },
  setup(__props) {
    const props = __props;
    const phase = useWeftLoop("var(--weft-duration-pulse)", "over");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-shimmer weft-vstack",
        style: _normalizeStyle({
          width: "100%",
          height: "100%",
          background: "var(--weft-color-surface)",
          opacity: 0.45 + _unref(phase) * 0.35,
          "border-radius": props.radius,
          "justify-content": "center"
        })
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
