import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "CameraRing",
  props: {
    across: { type: Number, required: true },
    speaking: { type: Boolean, required: false, default: false },
    share: { type: Number, required: false, default: 0 }
  },
  setup(__props) {
    const props = __props;
    const out = useWeftLoop(props.speaking ? "var(--weft-duration-rippleQuick)" : "var(--weft-duration-ripple)", "over", 0, props.share);
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-camera-ring weft-vstack",
        style: _normalizeStyle({
          width: `${props.across}px`,
          height: `${props.across}px`,
          "border-radius": "var(--weft-radius-pill)",
          border: `${2}px solid ${props.speaking ? "var(--weft-color-lime)" : "var(--weft-color-ringQuiet)"}`,
          opacity: 0.55 - _unref(out) * 0.55,
          transform: `scale(${1 + _unref(out) * 2.4})`,
          "justify-content": "center"
        }),
        "aria-hidden": "true"
      }, [..._cache[0] || (_cache[0] = [
        _createElementVNode("div", { class: "weft-spacer" }, null, -1)
      ])], 4);
    };
  }
});
