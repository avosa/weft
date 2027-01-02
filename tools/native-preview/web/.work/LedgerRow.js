import { defineComponent as _defineComponent } from "vue";
import { openBlock as _openBlock, createBlock as _createBlock, createCommentVNode as _createCommentVNode, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, createElementBlock as _createElementBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 600,
    color: "var(--weft-color-fg)",
    "--weft-line-limit": 1
  }
};
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "LedgerRow",
  props: {
    who: { type: String, required: true },
    when: { type: String, required: true },
    amount: { type: String, required: true },
    came: { type: Boolean, required: false, default: false },
    mark: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  setup(__props) {
    const props = __props;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-ledger-row weft-hstack",
        style: { gap: "var(--weft-space-xs)", height: "46px", width: "100%", "justify-content": "center" },
        "aria-label": props.label,
        role: "group"
      }, [
        _createElementVNode("div", {
          class: "weft-zstack",
          style: _normalizeStyle({
            width: "30px",
            flex: "none",
            height: "30px",
            background: props.came ? "var(--weft-color-warningSoft)" : "var(--weft-color-surface2)",
            "border-radius": "var(--weft-radius-pill)"
          })
        }, [
          props.came ? (_openBlock(), _createBlock(Icon, {
            key: 0,
            name: props.mark,
            tint: "var(--weft-color-warning)"
          }, null, 8, ["name"])) : _createCommentVNode("v-if", true)
        ], 4),
        _createElementVNode("div", _hoisted_2, [
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.who), 1),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.when), 1)
        ]),
        _cache[0] || (_cache[0] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
        _createElementVNode("span", {
          class: "weft-text",
          style: _normalizeStyle({
            font: "var(--weft-type-callout)",
            "font-weight": 800,
            color: props.came ? "var(--weft-color-lime)" : "var(--weft-color-fgMuted)"
          })
        }, _toDisplayString(props.amount), 5)
      ], 8, _hoisted_1);
    };
  }
});
