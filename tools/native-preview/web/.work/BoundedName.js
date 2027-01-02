import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "BoundedName",
  props: {
    text: { type: String, required: true },
    tint: { type: null, required: false, default: "var(--weft-color-ink)" },
    style: { type: null, required: false, default: "var(--weft-type-label)" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("span", {
        class: "weft-bounded-name weft-text",
        style: _normalizeStyle({ font: props.style, color: props.tint, "--weft-line-limit": 1 })
      }, _toDisplayString(props.text), 5);
    };
  }
});
