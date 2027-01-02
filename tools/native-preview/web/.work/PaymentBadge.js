import { defineComponent as _defineComponent } from "vue";
import { unref as _unref, createVNode as _createVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
import { ref } from "vue";
const Icon = { name: "Icon", render: () => null };
import { useWeftLoop } from "./weft-width.ts";
export default _defineComponent({
  __name: "PaymentBadge",
  props: {
    tone: { type: String, required: true },
    arriving: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    const landed = useWeftLoop("var(--weft-duration-liquid)", "once");
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-payment-badge weft-vstack",
        style: _normalizeStyle({
          width: "36px",
          height: "36px",
          background: props.tone === "request" ? "var(--weft-gradient-request)" : props.tone === "received" ? "var(--weft-gradient-received)" : "var(--weft-gradient-sent)",
          "border-radius": "var(--weft-radius-md)",
          transform: `scale(${props.arriving ? 1 + _unref(landed) * 0.12 : 1})`,
          "justify-content": "center"
        }),
        "aria-hidden": "true"
      }, [
        _createVNode(Icon, {
          name: props.tone === "request" ? "arrow-down" : props.tone === "received" ? "dollar" : "arrow-up",
          tint: "var(--weft-color-onAccent)",
          size: 13
        }, null, 8, ["name"])
      ], 4);
    };
  }
});
