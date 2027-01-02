import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, normalizeStyle as _normalizeStyle } from "vue";
const _hoisted_1 = {
  class: "weft-tier-row weft-hstack",
  style: {
    "align-items": "center",
    gap: "var(--weft-space-fine18)",
    "padding-block": "var(--weft-space-fine17)",
    width: "100%",
    "justify-content": "center"
  },
  role: "group"
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-fine9)", flex: "1 1 0%", "min-width": "0" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-title)",
    "font-weight": 800,
    "letter-spacing": "-0.4px",
    color: "var(--weft-color-fg)"
  }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-fine7)" }
};
const LeagueCrest = { name: "LeagueCrest", render: () => null };
export default _defineComponent({
  __name: "TierRow",
  props: {
    name: { type: String, required: true },
    topCode: { type: String, required: true },
    codes: { type: Array, required: true },
    mine: { type: String, required: false, default: "" },
    reached: { type: Array, required: false, default: () => [] },
    wash: { type: null, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(LeagueCrest, {
          code: props.topCode,
          size: 56
        }, null, 8, ["code"]),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.name), 1),
          _createElementVNode("div", _hoisted_4, [
            (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.codes, (code) => {
              return _openBlock(), _createElementBlock("span", {
                key: code,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": 700,
                  color: code === props.mine ? "var(--weft-color-ink)" : props.reached.includes(code) ? "var(--weft-color-fg)" : "var(--weft-color-fgMuted)",
                  width: "40px",
                  flex: "none",
                  height: "32px",
                  background: code === props.mine ? "var(--weft-color-accent)" : props.reached.includes(code) ? props.wash : "var(--weft-color-clear)",
                  "border-radius": "var(--weft-radius-pill)",
                  border: `${1}px solid ${code === props.mine || props.reached.includes(code) ? "var(--weft-color-clear)" : "var(--weft-color-borderStrong)"}`,
                  "text-align": "center",
                  "align-content": "center"
                })
              }, _toDisplayString(code), 5);
            }), 128))
          ])
        ])
      ]);
    };
  }
});
