import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, createElementVNode as _createElementVNode, createVNode as _createVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = {
  class: "weft-end-live-confirm weft-vstack",
  style: { gap: "var(--weft-space-md)", padding: "var(--weft-space-lg)", width: "100%", "max-width": "340px" }
};
const _hoisted_2 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 700, color: "var(--weft-color-onMedia)" },
  role: "heading",
  "aria-level": "2"
};
const _hoisted_3 = ["aria-label"];
const _hoisted_4 = {
  class: "weft-text",
  style: { font: "var(--weft-type-title)", "font-weight": 700, color: "var(--weft-color-onMedia)" }
};
const _hoisted_5 = {
  class: "weft-text",
  style: { font: "var(--weft-type-footnote)", color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_6 = {
  key: 0,
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)", width: "100%" }
};
const _hoisted_7 = {
  class: "weft-text",
  style: { font: "var(--weft-type-caption)", "font-weight": 600, color: "var(--weft-color-onMediaMuted)" }
};
const _hoisted_8 = { class: "weft-scroll weft-scroll-across" };
const _hoisted_9 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)" }
};
const _hoisted_10 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-sm)" }
};
const _hoisted_11 = ["aria-label"];
const _hoisted_12 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-md)",
    height: "52px",
    background: "var(--weft-color-onMediaPane)",
    "border-radius": "var(--weft-radius-pill)"
  }
};
const _hoisted_13 = {
  class: "weft-text",
  style: { font: "var(--weft-type-callout)", "font-weight": 600, color: "var(--weft-color-onMedia)" }
};
const _hoisted_14 = ["aria-label"];
const _hoisted_15 = {
  class: "weft-hstack",
  style: {
    gap: "var(--weft-space-xxs)",
    "padding-inline": "var(--weft-space-md)",
    width: "100%",
    height: "52px",
    background: "var(--weft-color-coral)",
    "border-radius": "var(--weft-radius-pill)",
    "justify-content": "center"
  }
};
const _hoisted_16 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-callout)",
    "font-weight": 700,
    color: "var(--weft-color-ink)",
    "--weft-line-limit": 1
  }
};
const Icon = { name: "Icon", render: () => null };
export default _defineComponent({
  __name: "EndLiveConfirm",
  props: {
    title: { type: String, required: true },
    viewers: { type: String, required: true },
    viewersLabel: { type: String, required: true },
    keepLabel: { type: String, required: true },
    endLabel: { type: String, required: true },
    sendLabel: { type: String, required: false, default: "" },
    hasSomewhere: { type: Boolean, required: false, default: false },
    sending: { type: Boolean, required: false, default: false }
  },
  emits: ["keep", "end"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("span", _hoisted_2, _toDisplayString(props.title), 1),
        _createElementVNode("div", {
          class: "weft-hstack",
          style: { gap: "var(--weft-space-xxs)" },
          "aria-label": props.viewersLabel,
          role: "group"
        }, [
          _createVNode(Icon, {
            name: "eye",
            tint: "var(--weft-color-onMediaMuted)",
            size: 14
          }),
          _createElementVNode("span", _hoisted_4, _toDisplayString(props.viewers), 1),
          _createElementVNode("span", _hoisted_5, _toDisplayString(props.viewersLabel), 1)
        ], 8, _hoisted_3),
        props.hasSomewhere ? (_openBlock(), _createElementBlock("div", _hoisted_6, [
          _createElementVNode("span", _hoisted_7, _toDisplayString(props.sendLabel), 1),
          _createElementVNode("div", _hoisted_8, [
            _createElementVNode("div", _hoisted_9, [
              _renderSlot(_ctx.$slots, "default")
            ])
          ])
        ])) : _createCommentVNode("v-if", true),
        _createElementVNode("div", _hoisted_10, [
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[0] || (_cache[0] = ($event) => emit("keep")),
            "aria-label": props.keepLabel
          }, [
            _createElementVNode("div", _hoisted_12, [
              _createVNode(Icon, {
                name: "rotate",
                tint: "var(--weft-color-onMedia)",
                size: 15
              }),
              _createElementVNode("span", _hoisted_13, _toDisplayString(props.keepLabel), 1)
            ])
          ], 8, _hoisted_11),
          _createElementVNode("button", {
            class: "weft-button",
            type: "button",
            onClick: _cache[1] || (_cache[1] = ($event) => emit("end")),
            style: { flex: "1 1 0%", "min-width": "0" },
            "aria-label": props.sending ? props.sendLabel : props.endLabel
          }, [
            _createElementVNode("div", _hoisted_15, [
              _createVNode(Icon, {
                name: props.sending ? "share-arrow" : "x",
                tint: "var(--weft-color-ink)",
                size: 15
              }, null, 8, ["name"]),
              _createElementVNode("span", _hoisted_16, _toDisplayString(props.sending ? props.sendLabel : props.endLabel), 1)
            ])
          ], 8, _hoisted_14)
        ])
      ]);
    };
  }
});
