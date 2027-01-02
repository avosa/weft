import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const LiveAerial = { name: "LiveAerial", render: () => null };
export default _defineComponent({
  __name: "LiveMark",
  props: {
    ink: { type: null, required: true },
    word: { type: String, required: true },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-live-mark weft-vstack",
        style: { gap: "var(--weft-space-none)", width: "44px", height: "38px", "justify-content": "center" },
        "aria-label": props.label
      }, [
        _createVNode(LiveAerial, {
          tint: props.ink
        }, null, 8, ["tint"]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-micro)",
            color: props.ink,
            "--weft-line-limit": 1,
            width: "30px",
            height: "21px",
            flex: "none",
            "border-radius": "var(--weft-radius-xs)",
            border: `${1.8}px solid ${props.ink}`,
            "text-align": "center",
            "align-content": "center"
          })
        }, _toDisplayString(props.word), 5)
      ], 8, _hoisted_1);
    };
  }
});
