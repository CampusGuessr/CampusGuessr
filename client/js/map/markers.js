
import {Icon, Marker} from 'leaflet'
import { roundOver } from '../buttons.js'

let singleMarker;

export function initMarker(leafletMap){

    const pinnyIcon = new Icon({        
        iconUrl: 'assets/pinny.png',
        iconSize:     [38, 57], 
        iconAnchor:   [19, 57], 
    })

    leafletMap.on('click', function(e){
        if(singleMarker && !roundOver && leafletMap.getContainer().classList.contains('big')){
            singleMarker.setLatLng(e.latlng)
        } else if (!roundOver && leafletMap.getContainer().classList.contains('big')){
            singleMarker = new Marker((e.latlng),{icon: pinnyIcon}).addTo(leafletMap)
        }
    });
}

export function getMarkerLatLng(){
    if(singleMarker){
        return singleMarker.getLatLng();
    } else {
        return null;
    }
}