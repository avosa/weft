import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createCommentVNode as _createCommentVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    "padding-inline": "var(--weft-space-sm)",
    "padding-block": "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)", "--weft-line-limit": 1 }
};
const _hoisted_6 = {
  key: 0,
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgMuted)" }
};
export default _defineComponent({
  __name: "ResultRow",
  props: {
    title: { type: String, required: false, default: "" },
    named: { type: Boolean, required: false, default: false },
    detail: { type: String, required: false, default: "" },
    titleTint: { type: null, required: false, default: "var(--weft-color-fg)" },
    aside: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-result-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _renderSlot(_ctx.$slots, "lead"),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("div", _hoisted_4, [
              props.named ? _renderSlot(_ctx.$slots, "name", {}, undefined, undefined, 0) : _createCommentVNode("v-if", true),
              !props.named ? (_openBlock(), _createElementBlock("span", {
                key: 1,
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-footnote)",
                  "font-weight": 500,
                  color: props.titleTint,
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.title), 5)) : _createCommentVNode("v-if", true),
              _renderSlot(_ctx.$slots, "mark")
            ]),
            !(props.detail.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.detail), 1)) : _createCommentVNode("v-if", true)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          !(props.aside.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_6, _toDisplayString(props.aside), 1)) : _createCommentVNode("v-if", true),
          _renderSlot(_ctx.$slots, "trailing")
        ])
      ], 8, _hoisted_1);
    };
  }
});
