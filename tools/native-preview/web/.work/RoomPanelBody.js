import { defineComponent as _defineComponent } from "vue";
import { renderSlot as _renderSlot, createVNode as _createVNode, renderList as _renderList, Fragment as _Fragment, openBlock as _openBlock, createElementBlock as _createElementBlock, withCtx as _withCtx, createBlock as _createBlock, toDisplayString as _toDisplayString, createElementVNode as _createElementVNode } from "vue";
const _hoisted_1 = {
  class: "weft-room-panel-body weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-lg)", width: "100%" }
};
const _hoisted_2 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
const _hoisted_3 = {
  class: "weft-text",
  style: {
    font: "var(--weft-type-caption)",
    "font-weight": 600,
    color: "var(--weft-color-fgMuted)",
    "padding-top": "var(--weft-space-xxs)"
  }
};
const _hoisted_4 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
const _hoisted_5 = {
  class: "weft-vstack",
  style: { "align-items": "flex-start", gap: "var(--weft-space-xs)" }
};
import ListHeading from "./ListHeading.js";
import SheetRow from "./SheetRow.js";
import Tappable from "./Tappable.js";
export default _defineComponent({
  __name: "RoomPanelBody",
  props: {
    stageWord: { type: String, required: true },
    roomWord: { type: String, required: true },
    askingWord: { type: String, required: true },
    waitingWord: { type: String, required: true },
    waitingCount: { type: String, required: false, default: "" },
    stageWays: { type: Array, required: true },
    roomWays: { type: Array, required: true },
    chatWord: { type: String, required: true },
    chatLabel: { type: String, required: true },
    chatOn: { type: Boolean, required: false, default: true }
  },
  emits: ["way"],
  setup(__props, { emit: __emit }) {
    const props = __props;
    const emit = __emit;
    return (_ctx, _cache) => {
      return _openBlock(), _createElementBlock("div", _hoisted_1, [
        _renderSlot(_ctx.$slots, "name"),
        _createElementVNode("div", _hoisted_2, [
          _createVNode(ListHeading, {
            word: props.stageWord
          }, null, 8, ["word"]),
          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.stageWays, (way) => {
            return _openBlock(), _createBlock(Tappable, {
              key: way.id,
              label: way.said,
              onTap: ($event) => emit("way", way.id)
            }, {
              default: _withCtx(() => [
                _createVNode(SheetRow, {
                  title: way.word,
                  detail: way.said,
                  mark: way.mark
                }, null, 8, ["title", "detail", "mark"])
              ]),
              _: 2
            }, 1032, ["label", "onTap"]);
          }), 128)),
          _createElementVNode("span", _hoisted_3, _toDisplayString(props.askingWord), 1),
          _renderSlot(_ctx.$slots, "asking")
        ]),
        _createElementVNode("div", _hoisted_4, [
          _createVNode(ListHeading, {
            word: props.roomWord
          }, null, 8, ["word"]),
          _createVNode(SheetRow, {
            title: props.chatWord,
            detail: props.chatLabel,
            mark: props.chatOn ? "message" : "bell-off"
          }, {
            default: _withCtx(() => [
              _renderSlot(_ctx.$slots, "chat")
            ]),
            _: 3
          }, 8, ["title", "detail", "mark"]),
          (_openBlock(true), _createElementBlock(_Fragment, null, _renderList(props.roomWays, (way) => {
            return _openBlock(), _createBlock(Tappable, {
              key: way.id,
              label: way.said,
              onTap: ($event) => emit("way", way.id)
            }, {
              default: _withCtx(() => [
                _createVNode(SheetRow, {
                  title: way.word,
                  detail: way.said,
                  mark: way.mark
                }, null, 8, ["title", "detail", "mark"])
              ]),
              _: 2
            }, 1032, ["label", "onTap"]);
          }), 128))
        ]),
        _createElementVNode("div", _hoisted_5, [
          _createVNode(ListHeading, {
            word: props.waitingWord,
            count: props.waitingCount
          }, null, 8, ["word", "count"]),
          _renderSlot(_ctx.$slots, "waiting")
        ])
      ]);
    };
  }
});
