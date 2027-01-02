import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "StatusDot",
  props: {
    tint: { type: null, required: true },
    pending: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    const breath = useWeftLoop("var(--weft-duration-spring)", "back");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-status-dot weft-vstack",
        style: _normalizeStyle({
          width: "7px",
          height: "7px",
          background: props.tint,
          opacity: props.pending ? 1 - _unref(breath) * 0.55 : 1,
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
