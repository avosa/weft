import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createBlock as _createBlock } from "vue";
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "LivePulse",
  props: {
    name: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    const breath = useWeftLoop("var(--weft-duration-spring)", "back");
    return (_ctx, _cache) => {
      return _openBlock(), _createBlock(Icon, {
        class: "weft-live-pulse",
        name: props.name,
        tint: "var(--weft-color-onAccent)",
        size: 13,
        style: _normalizeStyle({ transform: `scale(${1 - _unref(breath) * 0.2})`, opacity: 1 - _unref(breath) * 0.45 }),
        "aria-hidden": "true"
      }, null, 8, ["name", "style"]);
    };
  }
});
