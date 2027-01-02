import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "GhostMark",
  props: {
    mark: { type: String, required: true },
    size: { type: null, required: false, default: "var(--weft-space-xl)" }
  },
  setup(__props) {
    const props = __props;
    const breath = useWeftLoop("var(--weft-duration-pulse)", "back");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-ghost-mark weft-zstack",
        style: _normalizeStyle({
          width: props.size,
          height: props.size,
          background: "var(--weft-color-accentSubtle)",
          "border-radius": "var(--weft-radius-pill)",
          transform: `scale(${1 + _unref(breath) * 0.08})`
        })
      }, [
        _createVNode(Icon, {
          name: props.mark,
          tint: "var(--weft-color-accent)",
          size: 13
        }, null, 8, ["name"])
      ], 4);
    };
  }
});
