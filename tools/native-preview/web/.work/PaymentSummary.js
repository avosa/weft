import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock, renderSlot as _renderSlot, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)" }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-fg)" }
};
import PaymentBadge from "./PaymentBadge.js";
import StatusLine from "./StatusLine.js";
export default _defineComponent({
  __name: "PaymentSummary",
  props: {
    tone: { type: String, required: true },
    heading: { type: String, required: true },
    amount: { type: String, required: true },
    symbol: { type: String, required: true },
    memo: { type: [String, null], required: false },
    status: { type: [String, null], required: false },
    statusTint: { type: null, required: false, default: "var(--weft-color-fgMuted)" },
    pending: { type: Boolean, required: false, default: false },
    tint: { type: null, required: false, default: "var(--weft-color-sentTint)" },
    line: { type: null, required: false, default: "var(--weft-color-border)" }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-payment-summary weft-vstack",
        style: _normalizeStyle({
          "align-items": "flex-start",
          gap: "var(--weft-space-sm)",
          padding: "var(--weft-space-md)",
          background: props.tint,
          "border-radius": "var(--weft-radius-lg)",
          border: `${1}px solid ${props.line}`,
          width: "100%",
          "max-width": "260px"
        })
      }, [
        _createElementVNode("div", _hoisted_1, [
          _createVNode(PaymentBadge, {
            tone: props.tone
          }, null, 8, ["tone"]),
          _createElementVNode("div", _hoisted_2, [
            _createElementVNode("span", _hoisted_3, _toDisplayString(props.heading), 1),
            _createElementVNode("div", _hoisted_4, [
              _createElementVNode("span", _hoisted_5, _toDisplayString(props.amount), 1),
              _createElementVNode("span", _hoisted_6, _toDisplayString(props.symbol), 1)
            ])
          ]),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
        ]),
        props.memo !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(props.memo ?? ""), 1)) : _createCommentVNode("v-if", true),
        props.status !== undefined ? (_openBlock(), _createBlock(StatusLine, {
          key: 1,
          label: props.status,
          tint: props.statusTint,
          dotTint: props.statusTint,
          pending: props.pending
        }, null, 8, ["label", "tint", "dotTint", "pending"])) : _createCommentVNode("v-if", true),
        _renderSlot(_ctx.$slots, "default")
      ], 4);
    };
  }
});
