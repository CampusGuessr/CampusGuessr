
import {Icon, Marker, Polyline} from 'leaflet'
import { roundOver } from '../buttons.js'
import { myMap } from '../main.js'
export let singleMarker;
export let realMarker;

const pinnyIcon = new Icon({        
        iconUrl: 'assets/pinny.png',
        iconSize:     [38, 57], 
        iconAnchor:   [19, 57], 
    })

export function initMarker(leafletMap){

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

export function setResultMarker( {real}, myMap){
    realMarker = new Marker([real.lat, real.lng] , {icon: pinnyIcon}).addTo(myMap)
}

export function resetMarker(){
    if (singleMarker){
        myMap.removeLayer(singleMarker);
        singleMarker = null;
    }

    if (realMarker){
        myMap.removeLayer(realMarker);
        realMarker = null;
     }
}