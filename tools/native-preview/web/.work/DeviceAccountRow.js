import { defineComponent as _defineComponent } from "vue";
import { createVNode as _createVNode, toDisplayString as _toDisplayString, normalizeStyle as _normalizeStyle, createElementVNode as _createElementVNode, renderSlot as _renderSlot, openBlock as _openBlock, createElementBlock as _createElementBlock, createCommentVNode as _createCommentVNode } from "vue";
const _hoisted_1 = ["aria-label"];
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-none)" }
};
const _hoisted_3 = {
  class: "weft-hstack",
  style: { gap: "var(--weft-space-xxs)" }
};
const _hoisted_4 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-footnote)",
    color: "var(--weft-color-fgSubtle)",
    "--weft-line-limit": 1
  }
};
const _hoisted_5 = {
  key: 0,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-irisDeep)",
    "padding-inline": "var(--weft-space-xs)",
    height: "22px",
    background: "var(--weft-color-accentSubtle)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const _hoisted_6 = {
  key: 1,
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 800,
    color: "var(--weft-color-onAccent)",
    "padding-inline": "var(--weft-space-snug)",
    height: "20px",
    background: "var(--weft-color-accent)",
    "border-radius": "var(--weft-radius-pill)",
    "align-content": "center"
  }
};
const WeftAvatar = { name: "WeftAvatar", render: () => null };
export default _defineComponent({
  __name: "DeviceAccountRow",
  props: {
    name: { type: String, required: true },
    handle: { type: String, required: true },
    photoUrl: { type: [String, null], required: false },
    inUse: { type: Boolean, required: false, default: false },
    inUseLabel: { type: String, required: false, default: "" },
    waiting: { type: String, required: false, default: "" },
    label: { type: String, required: true }
  },
  emits: ["tap"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("button", {
        class: "weft-device-account-row weft-button",
        type: "button",
        onClick: _cache[0] || (_cache[0] = ($event) => emit("tap")),
        style: { width: "100%" },
        "aria-label": props.label
      }, [
        _createElementVNode("div", {
          class: "weft-hstack",
          style: _normalizeStyle({
            gap: "var(--weft-space-sm)",
            "padding-inline": "var(--weft-space-md)",
            height: "72px",
            width: "100%",
            background: props.inUse ? "var(--weft-color-accentSubtle)" : "var(--weft-color-clear)",
            "border-radius": "var(--weft-radius-lg)",
            "justify-content": "center"
          })
        }, [
          _createVNode(WeftAvatar, {
            url: props.photoUrl,
            name: props.name,
            size: 48,
            ringed: props.inUse
          }, null, 8, ["url", "name", "ringed"]),
          _createElementVNode("div", _hoisted_2, [
            _createElementVNode("div", _hoisted_3, [
              _createElementVNode("span", {
                class: "weft-text",
                style: _normalizeStyle({
                  font: "var(--weft-type-callout)",
                  "font-weight": props.inUse ? 700 : 600,
                  color: "var(--weft-color-fg)",
                  "--weft-line-limit": 1
                })
              }, _toDisplayString(props.name), 5),
              _renderSlot(_ctx.$slots, "default")
            ]),
            _createElementVNode("span", _hoisted_4, _toDisplayString(props.handle), 1)
          ]),
          _cache[1] || (_cache[1] = _createElementVNode("div", { class: "weft-spacer" }, null, -1)),
          props.inUse ? (_openBlock(), _createElementBlock("span", _hoisted_5, _toDisplayString(props.inUseLabel), 1)) : _createCommentVNode("v-if", true),
          !(props.waiting.length === 0) ? (_openBlock(), _createElementBlock("span", _hoisted_6, _toDisplayString(props.waiting), 1)) : _createCommentVNode("v-if", true)
        ], 4)
      ], 8, _hoisted_1);
    };
  }
});
