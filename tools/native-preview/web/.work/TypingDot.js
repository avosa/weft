import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftStillPreferred, useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "TypingDot",
  props: {
    after: { type: null, required: false, default: "var(--weft-duration-none)" }
  },
  setup(__props) {
    const props = __props;
    const breath = useWeftLoop("var(--weft-duration-tint)", "back", props.after);
    const weftStillPreferred = useWeftStillPreferred();
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-typing-dot weft-vstack",
        style: _normalizeStyle({
          width: "4px",
          height: "4px",
          background: "var(--weft-color-onMediaMuted)",
          "border-radius": "var(--weft-radius-pill)",
          opacity: _unref(weftStillPreferred) ? 1 : 0.5 + _unref(breath) * 0.5,
          transform: `scale(${_unref(weftStillPreferred) ? 1 : 0.6 + _unref(breath) * 0.4})`,
          "justify-content": "center"
        }),
        "aria-hidden": "true"
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
