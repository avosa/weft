import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, Fragment as _Fragment, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-dated-row weft-hstack",
  style: { gap: "var(--weft-space-sm)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-none)", width: "46px", flex: "none" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", color: "var(--weft-color-fg)" }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const _hoisted_8 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-accent)", "--weft-line-limit": 1 }
};
const _hoisted_9 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    color: "var(--weft-color-fgMuted)",
    "--weft-line-limit": 1
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "DatedRow",
  props: {
    month: { type: String, required: true },
    day: { type: String, required: true },
    title: { type: String, required: true },
    span: { type: String, required: true },
    note: { type: [String, null], required: false },
    hearts: { type: [String, null], required: false },
    coming: { type: Boolean, required: false, default: false }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", {
            class: "weft-text",
            style: _normalizeStyle({
              font: "var(--weft-type-caption)",
              color: props.coming ? "var(--weft-color-accent)" : "var(--weft-color-fgMuted)"
            })
          }, _toDisplayString(props.month), 5),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.day), 1)
        ]),
        _createElementVNode("div", _hoisted_4, [
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.title), 1),
          _createElementVNode("div", _hoisted_6, [
            _createElementVNode("span", _hoisted_7, _toDisplayString(props.span), 1),
            props.note !== undefined ? (_openBlock(), _createElementBlock("span", _hoisted_8, _toDisplayString(props.note ?? ""), 1)) : _createCommentVNode("v-if", true),
            props.hearts !== undefined ? (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
              _createVNode(Icon, { name: "heart-fill" }),
              _createElementVNode("span", _hoisted_9, _toDisplayString(props.hearts ?? ""), 1)
            ], 64)) : _createCommentVNode("v-if", true)
          ])
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
