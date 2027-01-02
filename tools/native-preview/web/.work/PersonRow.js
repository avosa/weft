import { defineComponent as _defineComponent } from "vue";
import { toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode, createVNode as _createVNode, createElementVNode as _createElementVNode, createBlock as _createBlock, renderSlot as _renderSlot } from "vue";
const _hoisted_1 = {
  class: "weft-person-row weft-hstack",
  style: { gap: "var(--weft-space-none)", width: "100%", "justify-content": "center" }
};
const _hoisted_2 = ["disabled", "aria-disabled", "aria-label"];
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xs)", height: "52px", width: "100%", "justify-content": "center" }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
import CountMark from "./CountMark.js";
const WeftPersonFace = { name: "WeftPersonFace", render: () => null };
export default _defineComponent({
  __name: "PersonRow",
  props: {
    name: { type: String, required: true },
    label: { type: String, required: true },
    tag: { type: String, required: false, default: "" },
    lead: { type: String, required: false, default: "" },
    sub: { type: String, required: false, default: "" },
    subMark: { type: String, required: false, default: "eye" },
    onMedia: { type: Boolean, required: false, default: false },
    opens: { type: Boolean, required: false, default: true }
  },
  emits: ["open"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _createElementVNode("button", {
          class: "weft-button",
          type: "button",
          onClick: _cache[0] || (_cache[0] = ($event) => emit("open")),
          disabled: !props.opens,
          "aria-disabled": !props.opens,
          style: _normalizeStyle({ "pointer-events": !props.opens ? "none" : "auto", flex: "1 1 0%", "min-width": "0" }),
          "aria-label": props.label
        }, [
          _createElementVNode("div", _hoisted_3, [
            !(props.lead.length === 0) ? (_openBlock(), _createElementBlock("span", {
              key: 0,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 800,
                color: props.onMedia ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-fgMuted)",
                width: "18px",
                flex: "none",
                "text-align": "center"
              })
            }, _toDisplayString(props.lead), 5)) : _createCommentVNode("v-if", true),
            _createVNode(WeftPersonFace, {
              name: props.name,
              size: 36
            }, null, 8, ["name"]),
            _createElementVNode("div", _hoisted_4, [
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": 600,
                  color: props.onMedia ? "var(--weft-color-onMedia)" : "var(--weft-color-fg)",
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.name), 5),
              !(props.sub.length === 0) ? (_openBlock(), _createBlock(CountMark, {
                key: 0,
                mark: props.subMark,
                value: props.sub
              }, null, 8, ["mark", "value"])) : _createCommentVNode("v-if", true)
            ]),
            _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
            !(props.tag.length === 0) ? (_openBlock(), _createElementBlock("span", {
              key: 1,
              class: "weft-text",
              style: _normalizeStyle({
                font: "var(--weft-type-caption)",
                "font-weight": 800,
                color: props.onMedia ? "var(--weft-color-onMediaMuted)" : "var(--weft-color-accent)",
                "padding-inline": "var(--weft-space-xs)",
                height: "20px",
                background: props.onMedia ? "var(--weft-color-clear)" : "var(--weft-color-irisSoft)",
                "border-radius": "var(--weft-radius-pill)",
                "align-content": "center"
              })
            }, _toDisplayString(props.tag), 5)) : _createCommentVNode("v-if", true)
          ])
        ], 12, _hoisted_2),
        _renderSlot(_ctx.$slots, "default")
      ]);
    };
  }
});
