import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "TrustMark",
  props: {
    said: { type: String, required: true },
    organization: { type: Boolean, required: false, default: false },
    small: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-trust-mark weft-hstack",
        style: _normalizeStyle({
          width: `${props.small ? 14 : 18}px`,
          height: `${props.small ? 14 : 18}px`,
          background: props.organization ? "var(--weft-color-iris2)" : "var(--weft-color-iris)",
          "border-radius": props.organization ? "var(--weft-radius-xs)" : "var(--weft-radius-pill)",
          "justify-content": "center"
        }),
        "aria-label": props.said
      }, [
        _createVNode(Icon, {
          name: "check",
          tint: "var(--weft-color-onAccent)",
          size: 13
        })
      ], 12, _hoisted_1);
    };
  }
});
