import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createElementVNode as _createElementVNode, toDisplayString as _toDisplayString, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createBlock as _createBlock } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-md)",
    "padding-block": "var(--weft-space-xs)",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_3 = {
  class: "weft-vstack",
  style: { gap: "var(--weft-space-xxs)", "align-items": "flex-start" }
};
const _hoisted_4 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", color: "var(--weft-color-fgSubtle)" }
};
const _hoisted_6 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_7 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-success)",
    "--weft-line-limit": 1
  }
};
const _hoisted_8 = {
  key: 2,
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-fgMuted)",
    "--weft-line-limit": 1
  }
};
const _hoisted_9 = {
  key: 5,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 700,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-xs)",
    height: "20px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "ConversationRow",
  props: {
    name: { type: String, required: true },
    preview: { type: String, required: true },
    when: { type: String, required: true },
    label: { type: String, required: true },
    typing: { type: String, required: false, default: "" },
    sealed: { type: Boolean, required: false, default: false },
    muted: { type: Boolean, required: false, default: false },
    unread: { type: String, required: false, default: "" },
    waiting: { type: Boolean, required: false, default: false }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-conversation-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", _hoisted_2, [
          _renderSlot(_ctx.$slots, "face"),
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("div", _hoisted_4, [
              _renderSlot(_ctx.$slots, "mark"),
              _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
              _createElementVNode("span", _hoisted_5, _toDisplayString(props.when), 1)
            ]),
            _createElementVNode("div", _hoisted_6, [
              !(props.typing.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_7, _toDisplayString(props.typing), 1)) : props.sealed ? _renderSlot(_ctx.$slots, "seal", {}, undefined, undefined, 1) : (_openBlock(), _createElementBlock("span", _hoisted_8, _toDisplayString(props.preview), 1)),
              _cache[2] || (_cache[2] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
              props.muted ? (_openBlock(), _createBlock(Icon, {
                key: 3,
                name: "bell-off",
                tint: "var(--weft-color-fgSubtle)"
              })) : _createCommentVNode("v-if", true),
              props.waiting ? _renderSlot(_ctx.$slots, "goss", {}, undefined, undefined, 4) : _createCommentVNode("v-if", true),
              !(props.unread.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_9, _toDisplayString(props.unread), 1)) : _createCommentVNode("v-if", true)
            ])
          ]),
          _renderSlot(_ctx.$slots, "camera")
        ])
      ], 8, _hoisted_1);
    };
  }
});
