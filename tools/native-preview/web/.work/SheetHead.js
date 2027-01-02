import { defineComponent as _defineComponent } from "vue";
import { createElementVNode as _createElementVNode, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, toDisplayString as _toDisplayString } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-sm)",
    "padding-inline": "var(--weft-space-md)",
    "padding-block": "var(--weft-space-sm)",
    width: "100%"
  }
};
const _hoisted_4 = ["aria-label"];
const _hoisted_5 = {
  class: "weft-hstack",
  style: {
    width: "32px",
    height: "32px",
    background: "var(--weft-color-surface2)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_6 = {
  class: "weft-text",
  style: { font: "var(--weft-type-headline)", color: "var(--weft-color-fg)", "--weft-line-limit": 1 },
  role: "heading",
  "aria-level": "2"
};
const CloseControl = { name: "CloseControl", render: () => null };
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "SheetHead",
  props: {
    said: { type: String, required: true },
    backWord: { type: String, required: true },
    closeWord: { type: String, required: true },
    hasBack: { type: Boolean, required: false, default: false },
    page: { type: Boolean, required: false, default: false }
  },
  emits: ["back", "close"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", {
        class: "weft-sheet-head weft-vstack",
        style: { gap: "var(--weft-space-none)", width: "100%" },
        "aria-label": props.said
      }, [
        !props.page ? (_openBlock(), _createElementBlock("button", {
          key: 0,
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("close")),
          style: { "padding-top": "var(--weft-space-xs)" },
          "aria-label": props.closeWord
        }, [..._cache[3] || (_cache[3] = [
          _createElementVNode("div", {
            class: "weft-vstack",
            style: {
              width: "36px",
              height: "4px",
              background: "var(--weft-color-handle)",
              "border-radius": "var(--weft-radius-pill)",
              "justify-content": "center"
            }
          }, [
            _createElementVNode("div", { class: "weft-spacer" })
          ], -1)
        ])], 8, _hoisted_2)) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_3, [
          props.hasBack ? (_openBlock(), _createElementBlock("button", {
            key: 0,
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("back")),
            "aria-label": props.backWord
          }, [
            _createElementVNode("div", _hoisted_5, [
              _createVNode(Icon, {
                name: "chevron-left",
                tint: "var(--weft-color-fg)"
              })
            ])
          ], 8, _hoisted_4)) : _createCommentVNode("v-if", true),
          _createElementVNode("span", _hoisted_6, _toDisplayString(props.said), 1),
          _cache[4] || (_cache[4] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          _createVNode(CloseControl, {
            onClose: _cache[2] || (_cache[2] = ($event) => emit("close"))
          })
        ])
      ], 8, _hoisted_1);
    };
  }
});
