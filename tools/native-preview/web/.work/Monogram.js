import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
export default _defineComponent({
  __name: "Monogram",
  props: {
    letters: { type: String, required: true },
    size: { type: null, required: false, default: "var(--weft-space-xl)" },
    square: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-monogram weft-zstack",
        style: _normalizeStyle({
          width: props.size,
          height: props.size,
          background: "var(--weft-color-accentSubtle)",
          "border-radius": props.square ? "var(--weft-radius-lg)" : "var(--weft-radius-pill)"
        })
      }, [
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-callout)",
            "font-size": `calc(${props.size} * 0.4)`,
            color: "var(--weft-color-irisDeep)"
          })
        }, _toDisplayString(props.letters), 5)
      ], 4);
    };
  }
});
