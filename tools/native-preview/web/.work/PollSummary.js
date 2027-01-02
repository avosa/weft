import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, renderSlot as _renderSlot, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = {
  class: "weft-poll-summary weft-vstack",
  style: {
    "align-items": "flex-start",
    gap: "var(--weft-space-sm)",
    padding: "var(--weft-space-md)",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-lg)",
    border: "1px solid var(--weft-color-border)",
    width: "100%",
    "max-width": "280px"
  }
};
const _hoisted_2 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_3 = {
  class: "weft-zstack",
  style: {
    width: "38px",
    flex: "none",
    height: "38px",
    background: "var(--weft-color-irisSoft)",
    "border-radius": "var(--weft-radius-md)"
  },
  "aria-hidden": "true"
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)", width: "100%" }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "PollSummary",
  props: {
    question: { type: String, required: true },
    foot: { type: String, required: true },
    closed: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("div", _hoisted_3, [
            _createVNode(Icon, {
              name: "poll",
              tint: "var(--weft-color-irisDeep)",
              size: 13
            })
          ]),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.question), 1)
        ]),
        _createElementVNode("div", _hoisted_5, [
          _renderSlot(_ctx.$slots, "default")
        ]),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-caption)",
            color: props.closed ? "var(--weft-color-fgMuted)" : "var(--weft-color-fgSubtle)",
            "--weft-line-limit": 1
          })
        }, _toDisplayString(props.foot), 5)
      ]);
    };
  }
});
