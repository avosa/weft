import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, createElementVNode as _createElementVNode, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, renderSlot as _renderSlot, toDisplayString as _toDisplayString } from "vue";
const _hoisted_1 = {
  class: "weft-leave-card weft-vstack",
  style: {
    gap: "var(--weft-space-none)",
    "align-items": "flex-start",
    width: "100%",
    "max-width": "240px",
    background: "var(--weft-color-surface)",
    "border-radius": "var(--weft-radius-xl)"
  }
};
const _hoisted_2 = ["aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-md)",
    "padding-inline": "var(--weft-space-md)",
    height: "60px",
    width: "100%",
    "justify-content": "center"
  }
};
const _hoisted_4 = {
  class: "weft-zstack",
  style: { width: "28px", flex: "none" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", color: "var(--weft-color-fg)" }
};
import MenuRow from "./MenuRow.js";
export default _defineComponent({
  __name: "LeaveCard",
  props: {
    deleteWord: { type: String, required: true },
    keepWord: { type: String, required: true },
    sendWord: { type: String, required: true },
    leaveWord: { type: String, required: true },
    offersKeep: { type: Boolean, required: false, default: true },
    offersLeave: { type: Boolean, required: false, default: false }
  },
  emits: ["delete", "keep", "send", "leave"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createVNode(MenuRow, {
          title: props.deleteWord,
          mark: "trash",
          tint: "var(--weft-color-danger)",
          onTap: _cache[0] || (_cache[0] = ($event) => emit("delete"))
        }, null, 8, ["title"]),
        _cache[7] || (_cache[7] = _createElementVNode("hr", {
          class: "weft-divider",
          style: { "border-top-color": "var(--weft-color-border)" }
        }, null, -1)),
        props.offersKeep ? (_openBlock(), _createElementBlock(_Fragment, { key: 0 }, [
          _createVNode(MenuRow, {
            title: props.keepWord,
            mark: "archive",
            onTap: _cache[1] || (_cache[1] = ($event) => emit("keep"))
          }, null, 8, ["title"]),
          _cache[4] || (_cache[4] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1))
        ], 64)) : _createCommentVNode("v-if", true),
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[2] || (_cache[2] = ($event) => emit("send")),
          style: { width: "100%" },
          "aria-label": props.sendWord
        }, [
          _createElementVNode("div", _hoisted_3, [
            _createElementVNode("div", _hoisted_4, [
              _renderSlot(_ctx.$slots, "face")
            ]),
            _createElementVNode("span", _hoisted_5, _toDisplayString(props.sendWord), 1),
            _cache[5] || (_cache[5] = _createElementVNode("div", { class: "weft-spacer" }, null, -1))
          ])
        ], 8, _hoisted_2),
        props.offersLeave ? (_openBlock(), _createElementBlock(_Fragment, { key: 1 }, [
          _cache[6] || (_cache[6] = _createElementVNode("hr", {
            class: "weft-divider",
            style: { "border-top-color": "var(--weft-color-border)" }
          }, null, -1)),
          _createVNode(MenuRow, {
            title: props.leaveWord,
            mark: "x",
            tint: "var(--weft-color-fgMuted)",
            onTap: _cache[3] || (_cache[3] = ($event) => emit("leave"))
          }, null, 8, ["title"])
        ], 64)) : _createCommentVNode("v-if", true)
      ]);
    };
  }
});
