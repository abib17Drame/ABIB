#!/usr/bin/python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Un faux BlueZ sur un bus à part : un téléphone qui compare un code, un clavier, un casque sans code.

    DBUS_SYSTEM_BUS_ADDRESS=... python3 bluez.py     (python3-dbus, python3-gi)
"""
import sys
import time

import dbus
import dbus.mainloop.glib
import dbus.service
from gi.repository import GLib

dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
BUS = dbus.bus.BusConnection(sys.argv[1]) if len(sys.argv) > 1 else dbus.SystemBus()
RADIO, APPAREIL, H = "org.bluez.Adapter1", "org.bluez.Device1", "/org/bluez/hci0"
OBJETS = {
    H: {RADIO: {"Powered": True, "Alias": "portable-awa", "Discoverable": False, "Pairable": False}},
    f"{H}/dev_1": {APPAREIL: {"Name": "Souris", "Alias": "Souris", "Paired": True, "Connected": True},
                   "org.bluez.Battery1": {"Percentage": dbus.Byte(80)}},
}
PROCHES = {"dev_2": ("Téléphone de Moussa", -40), "dev_3": ("Clavier K380", -55), "dev_4": ("Casque", -60)}
AGENT = {}


class Refus(dbus.DBusException):
    _dbus_error_name = "org.bluez.Error.AuthenticationFailed"


class Objet(dbus.service.Object):
    @dbus.service.method("org.freedesktop.DBus.ObjectManager", out_signature="a{oa{sa{sv}}}")
    def GetManagedObjects(self):
        return OBJETS

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ssv")
    def Set(self, interface, nom, valeur):
        OBJETS[self._object_path][interface][nom] = valeur
        print(round(time.time() % 1000, 2), self._object_path, nom, valeur, flush=True)

    @dbus.service.method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, nom):
        return OBJETS[self._object_path][interface][nom]

    @dbus.service.method("org.bluez.AgentManager1", in_signature="os", sender_keyword="qui")
    def RegisterAgent(self, chemin, _, qui=None):
        AGENT["ici"] = dbus.Interface(BUS.get_object(qui, chemin), "org.bluez.Agent1")

    @dbus.service.method("org.bluez.AgentManager1", in_signature="o")
    def RequestDefaultAgent(self, _):
        pass

    @dbus.service.method(RADIO)
    def StartDiscovery(self):
        for fin, (nom, force) in PROCHES.items():
            chemin = f"{H}/{fin}"
            OBJETS[chemin] = {APPAREIL: {"Name": nom, "Alias": nom, "Paired": False, "Connected": False, "RSSI": dbus.Int16(force)}}
            CHEMINS[chemin] = Objet(BUS, chemin)

    @dbus.service.method(RADIO)
    def StopDiscovery(self):
        print("recherche arrêtée", flush=True)

    @dbus.service.method(RADIO, in_signature="o")
    def RemoveDevice(self, chemin):
        del OBJETS[chemin]

    @dbus.service.method(APPAREIL)
    def Connect(self):
        OBJETS[self._object_path][APPAREIL]["Connected"] = True

    @dbus.service.method(APPAREIL)
    def Disconnect(self):
        OBJETS[self._object_path][APPAREIL]["Connected"] = False

    @dbus.service.method(APPAREIL, async_callbacks=("bien", "mal"))
    def Pair(self, bien, mal):
        def fini(*_):
            OBJETS[self._object_path][APPAREIL]["Paired"] = True
            bien()

        def refuse(e):
            print("refusé", e.get_dbus_name(), flush=True)
            mal(Refus())
        suite = {"reply_handler": fini, "error_handler": refuse, "timeout": 60}
        if self._object_path.endswith("2"):
            AGENT["ici"].RequestConfirmation(self._object_path, dbus.UInt32(42817), **suite)
        elif self._object_path.endswith("3"):
            AGENT["ici"].DisplayPasskey(self._object_path, dbus.UInt32(310), dbus.UInt16(0))
            GLib.timeout_add(8000, fini)
        else:
            fini()


CHEMINS = {c: Objet(BUS, c) for c in ["/", "/org/bluez", *OBJETS]}
BUS.request_name("org.bluez")
GLib.MainLoop().run()
