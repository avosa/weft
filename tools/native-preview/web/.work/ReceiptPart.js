import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-receipt-part weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-hair)",
    "padding-block": "var(--weft-space-fine13)",
    width: "100%"
  },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { "align-items": "center", gap: "var(--weft-space-xs)", width: "100%", "justify-content": "center" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", "font-weight": 700, color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { "align-items": "center", gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-headline)",
    "font-weight": 700,
    color: "var(--weft-color-fg)",
    "font-variant-numeric": "tabular-nums"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fgMuted)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 400,
    color: "var(--weft-color-fgMuted)",
    "padding-bottom": "var(--weft-space-fine7)"
  }
};
const _hoisted_8 = {
  class: "weft-zstack",
  style: { "align-items": "flex-start", width: "100%" }
};
export default _defineComponent({
  __name: "ReceiptPart",
  props: {
    title: { type: String, required: true },
    value: { type: String, required: true },
    of: { type: String, required: true },
    line: { type: String, required: true },
    weight: { type: Number, required: false, default: 1 },
    fill: { type: Number, required: false, default: 0 }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.title), 1),
          _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createElementVNode("div", _hoisted_4, [
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.value), 1),
            _createElementVNode("span", _hoisted_6, _toDisplayString(props.of), 1)
          ])
        ]),
        _createElementVNode("span", _hoisted_7, _toDisplayString(props.line), 1),
        _createElementVNode("div", _hoisted_8, [
          _cache[2] || (_cache[2] = _createElementVNode("div", {
            class: "weft-hstack",
            style: {
              gap: "var(--weft-space-none)",
              width: "100%",
              height: "8px",
              background: "var(--weft-color-onMediaHairline)",
              "border-radius": "var(--weft-radius-pill)",
              "justify-content": "center"
            }
          }, [
            _createElementVNode("div", { class: "weft-spacer" })
          ], -1)),
          _createElementVNode("div", {
            class: "weft-hstack",
            style: _normalizeStyle({
              gap: "var(--weft-space-none)",
              height: "8px",
              width: `${props.fill * 100}%`,
              background: "var(--weft-color-irisPale)",
              "border-radius": "var(--weft-radius-pill)"
            })
          }, [..._cache[1] || (_cache[1] = [
            _createElementVNode("div", { class: "weft-spacer" }, null, -1)
          ])], 4)
        ])
      ]);
    };
  }
});
